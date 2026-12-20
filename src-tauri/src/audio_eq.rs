//! Demand-driven Windows WASAPI Loopback -> 5-band Goertzel SSE bridge (`127.0.0.1:42913`).
//!
//! Spawns audio capture only while at least one Spotify SSE client is connected,
//! stopping 3 seconds after the last client disconnects (0% idle CPU).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{info, warn};

/// Localhost loopback port served to Spotify Desktop's `EventSource`.
pub const EQ_BRIDGE_PORT: u16 = 42913;

/// Serializable status snapshot returned to the Sourcetify Studio UI.
#[derive(Debug, Clone, Serialize)]
pub struct AudioBridgeStatus {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub connected_clients: usize,
    pub capturing: bool,
}

/// Shared state driving the loopback SSE server and demand-driven WASAPI thread.
pub struct AudioEqBridge {
    enabled: AtomicBool,
    running: AtomicBool,
    capturing: AtomicBool,
    shutdown: AtomicBool,
    connected_clients: AtomicUsize,
    bands_tx: watch::Sender<[f32; 5]>,
    bands_rx: watch::Receiver<[f32; 5]>,
}

impl Default for AudioEqBridge {
    fn default() -> Self {
        Self::new(true)
    }
}

impl AudioEqBridge {
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        let (bands_tx, bands_rx) = watch::channel([0.0f32; 5]);
        Self {
            enabled: AtomicBool::new(enabled),
            running: AtomicBool::new(false),
            capturing: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            connected_clients: AtomicUsize::new(0),
            bands_tx,
            bands_rx,
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
        if !enabled {
            let _ = self.bands_tx.send([0.0f32; 5]);
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        self.enabled.store(false, Ordering::Relaxed);
    }

    #[must_use]
    pub fn status(&self) -> AudioBridgeStatus {
        AudioBridgeStatus {
            enabled: self.enabled.load(Ordering::Relaxed),
            running: self.running.load(Ordering::Relaxed),
            port: EQ_BRIDGE_PORT,
            connected_clients: self.connected_clients.load(Ordering::Relaxed),
            capturing: self.capturing.load(Ordering::Relaxed),
        }
    }

    /// Starts the `127.0.0.1:42913` SSE server and demand-driven capture supervisor.
    pub fn start(self: &Arc<Self>) {
        let bridge = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let addr = format!("127.0.0.1:{EQ_BRIDGE_PORT}");
            let listener = match TcpListener::bind(&addr).await {
                Ok(l) => l,
                Err(err) => {
                    warn!(error = %err, addr = %addr, "Failed to bind WASAPI EQ bridge");
                    return;
                }
            };
            bridge.running.store(true, Ordering::Relaxed);
            info!(addr = %addr, "WASAPI audio EQ bridge listening");

            let supervisor = Arc::clone(&bridge);
            std::thread::Builder::new()
                .name("sourcetify-eq-supervisor".into())
                .spawn(move || run_capture_supervisor(supervisor))
                .ok();

            loop {
                if bridge.shutdown.load(Ordering::Relaxed) {
                    break;
                }
                match tokio::time::timeout(Duration::from_millis(500), listener.accept()).await {
                    Ok(Ok((stream, _))) => {
                        let conn_bridge = Arc::clone(&bridge);
                        tokio::spawn(async move {
                            let _ = handle_client(conn_bridge, stream).await;
                        });
                    }
                    Ok(Err(err)) => {
                        warn!(error = %err, "EQ bridge accept error");
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                    Err(_) => {}
                }
            }
            bridge.running.store(false, Ordering::Relaxed);
        });
    }
}

async fn handle_client(bridge: Arc<AudioEqBridge>, mut stream: TcpStream) -> std::io::Result<()> {
    let mut req_buf = [0u8; 1024];
    let n = tokio::time::timeout(Duration::from_secs(3), stream.read(&mut req_buf))
        .await
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "read timeout"))??;
    if n == 0 {
        return Ok(());
    }
    let req = String::from_utf8_lossy(&req_buf[..n]);
    let first_line = req.lines().next().unwrap_or("");

    if first_line.starts_with("OPTIONS ") {
        let resp = "HTTP/1.1 204 No Content\r\n\
                    Access-Control-Allow-Origin: *\r\n\
                    Access-Control-Allow-Methods: GET, OPTIONS\r\n\
                    Access-Control-Allow-Headers: Content-Type\r\n\
                    Content-Length: 0\r\n\
                    Connection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    if first_line.starts_with("GET /health ") {
        let st = bridge.status();
        let body = format!(
            r#"{{"ok":true,"enabled":{},"clients":{},"capturing":{}}}"#,
            st.enabled, st.connected_clients, st.capturing
        );
        let resp = format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Access-Control-Allow-Origin: *\r\n\
             Cache-Control: no-cache\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    if !first_line.starts_with("GET /eq ") {
        let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    let headers = "HTTP/1.1 200 OK\r\n\
                   Content-Type: text/event-stream\r\n\
                   Cache-Control: no-cache\r\n\
                   Connection: keep-alive\r\n\
                   Access-Control-Allow-Origin: *\r\n\r\n";
    stream.write_all(headers.as_bytes()).await?;
    stream.flush().await?;

    struct ClientGuard(Arc<AudioEqBridge>);
    impl Drop for ClientGuard {
        fn drop(&mut self) {
            self.0.connected_clients.fetch_sub(1, Ordering::Relaxed);
        }
    }

    bridge.connected_clients.fetch_add(1, Ordering::Relaxed);
    let _guard = ClientGuard(Arc::clone(&bridge));
    let mut rx = bridge.bands_rx.clone();
    let mut interval = tokio::time::interval(Duration::from_millis(33)); // ~30Hz

    loop {
        interval.tick().await;
        if bridge.shutdown.load(Ordering::Relaxed) {
            break;
        }
        let bands = *rx.borrow_and_update();
        let active = bridge.enabled.load(Ordering::Relaxed);
        let payload = format!(
            "data: {{\"bands\":[{:.3},{:.3},{:.3},{:.3},{:.3}],\"active\":{}}}\n\n",
            bands[0], bands[1], bands[2], bands[3], bands[4], active
        );
        if stream.write_all(payload.as_bytes()).await.is_err() {
            break;
        }
    }

    Ok(())
}

/// 5-band Goertzel analyzer targeting musical sub-bass, bass, low-mid, high-mid, and treble.
#[cfg_attr(not(windows), allow(dead_code))]
struct GoertzelAnalyzer {
    freqs: [f32; 5],
    sample_rate: f32,
    window: [f32; 256],
    pos: usize,
    envelope: [f32; 5],
}

#[cfg_attr(not(windows), allow(dead_code))]
impl GoertzelAnalyzer {
    fn new(sample_rate: f32) -> Self {
        Self {
            freqs: [90.0, 220.0, 550.0, 1400.0, 4000.0],
            sample_rate: sample_rate.max(8000.0),
            window: [0.0; 256],
            pos: 0,
            envelope: [0.0; 5],
        }
    }

    fn push_sample(&mut self, sample: f32) -> Option<[f32; 5]> {
        self.window[self.pos] = sample;
        self.pos += 1;
        if self.pos < self.window.len() {
            return None;
        }
        self.pos = 0;

        let n = self.window.len() as f32;
        let mut out = [0.0f32; 5];
        for (idx, &freq) in self.freqs.iter().enumerate() {
            let omega = 2.0 * std::f32::consts::PI * freq / self.sample_rate;
            let coeff = 2.0 * omega.cos();
            let mut s1 = 0.0f32;
            let mut s2 = 0.0f32;
            for (k, &x) in self.window.iter().enumerate() {
                // Hann window reduces spectral leakage across nearby bins.
                let w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * k as f32 / (n - 1.0)).cos());
                let s0 = x * w + coeff * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
            let mag = (power.sqrt() / (n * 0.25)).max(0.0);
            // Perceptual log scaling with subtle treble compensation.
            let boost = match idx {
                0 => 1.05,
                1 => 1.25,
                2 => 1.65,
                3 => 2.2,
                _ => 2.8,
            };
            let normalized = ((1.0 + mag * boost * 6.0).ln() / 2.1).clamp(0.0, 1.0);
            let prev = self.envelope[idx];
            let next = if normalized > prev {
                prev + (normalized - prev) * 0.65
            } else {
                prev * 0.78
            };
            self.envelope[idx] = next.clamp(0.0, 1.0);
            out[idx] = self.envelope[idx];
        }
        Some(out)
    }
}

#[cfg(windows)]
fn run_capture_supervisor(bridge: Arc<AudioEqBridge>) {
    while !bridge.shutdown.load(Ordering::Relaxed) {
        let should_capture = bridge.enabled.load(Ordering::Relaxed)
            && bridge.connected_clients.load(Ordering::Relaxed) > 0;
        if !should_capture {
            std::thread::sleep(Duration::from_millis(250));
            continue;
        }
        bridge.capturing.store(true, Ordering::Relaxed);
        if let Err(err) = run_wasapi_loopback(&bridge) {
            warn!(error = %err, "WASAPI loopback capture stopped");
        }
        bridge.capturing.store(false, Ordering::Relaxed);
        let _ = bridge.bands_tx.send([0.0f32; 5]);
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(not(windows))]
fn run_capture_supervisor(bridge: Arc<AudioEqBridge>) {
    while !bridge.shutdown.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(windows)]
fn run_wasapi_loopback(bridge: &AudioEqBridge) -> windows::core::Result<()> {
    use std::time::Instant;
    use windows::Win32::Media::Audio::{
        AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
        IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX,
        eConsole, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    };

    const WAVE_FORMAT_PCM: u16 = 1;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        struct ComGuard;
        impl Drop for ComGuard {
            fn drop(&mut self) {
                unsafe { CoUninitialize() };
            }
        }
        let _com = ComGuard;

        let mut last_client_seen = Instant::now();

        'device: loop {
            if bridge.shutdown.load(Ordering::Relaxed) || !bridge.enabled.load(Ordering::Relaxed) {
                return Ok(());
            }

            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let audio_client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let mix_format_ptr: *mut WAVEFORMATEX = audio_client.GetMixFormat()?;
            if mix_format_ptr.is_null() {
                return Ok(());
            }
            let mix_fmt = *mix_format_ptr;
            let sample_rate = mix_fmt.nSamplesPerSec as f32;
            let channels = mix_fmt.nChannels.max(1) as usize;
            let bits = mix_fmt.wBitsPerSample;
            let tag = mix_fmt.wFormatTag;
            let is_float = (tag == WAVE_FORMAT_IEEE_FLOAT && bits == 32)
                || (tag == WAVE_FORMAT_EXTENSIBLE && bits == 32);
            let is_pcm16 = tag == WAVE_FORMAT_PCM && bits == 16;

            let buffer_duration_100ns = 400_000; // 40ms
            let init_res = audio_client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                buffer_duration_100ns,
                0,
                mix_format_ptr,
                None,
            );
            CoTaskMemFree(Some(mix_format_ptr.cast()));
            init_res?;

            let capture: IAudioCaptureClient = audio_client.GetService()?;
            audio_client.Start()?;

            let mut analyzer = GoertzelAnalyzer::new(sample_rate);
            let mut silent_ticks = 0u32;

            loop {
                if bridge.shutdown.load(Ordering::Relaxed)
                    || !bridge.enabled.load(Ordering::Relaxed)
                {
                    let _ = audio_client.Stop();
                    return Ok(());
                }
                if bridge.connected_clients.load(Ordering::Relaxed) > 0 {
                    last_client_seen = Instant::now();
                } else if last_client_seen.elapsed() > Duration::from_secs(3) {
                    let _ = audio_client.Stop();
                    return Ok(());
                }

                let mut got_audio = false;
                loop {
                    let packet_len = match capture.GetNextPacketSize() {
                        Ok(len) => len,
                        Err(err) if err.code() == AUDCLNT_E_DEVICE_INVALIDATED => {
                            let _ = audio_client.Stop();
                            std::thread::sleep(Duration::from_millis(250));
                            continue 'device;
                        }
                        Err(err) => {
                            let _ = audio_client.Stop();
                            return Err(err);
                        }
                    };
                    if packet_len == 0 {
                        break;
                    }

                    let mut data_ptr: *mut u8 = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut flags = 0u32;
                    let res =
                        capture.GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None);
                    if let Err(err) = res {
                        let _ = audio_client.Stop();
                        if err.code() == AUDCLNT_E_DEVICE_INVALIDATED {
                            std::thread::sleep(Duration::from_millis(250));
                            continue 'device;
                        }
                        return Err(err);
                    }

                    if !data_ptr.is_null() && num_frames > 0 && (flags & 0x2) == 0 {
                        got_audio = true;
                        let frames = num_frames as usize;
                        if is_float {
                            let slice = std::slice::from_raw_parts(
                                data_ptr.cast::<f32>(),
                                frames * channels,
                            );
                            for frame in slice.chunks_exact(channels) {
                                let sum: f32 = frame.iter().copied().sum();
                                let mono = sum / channels as f32;
                                if let Some(bands) = analyzer.push_sample(mono) {
                                    let _ = bridge.bands_tx.send(bands);
                                }
                            }
                        } else if is_pcm16 {
                            let slice = std::slice::from_raw_parts(
                                data_ptr.cast::<i16>(),
                                frames * channels,
                            );
                            for frame in slice.chunks_exact(channels) {
                                let sum: f32 = frame.iter().map(|&s| f32::from(s) / 32768.0).sum();
                                let mono = sum / channels as f32;
                                if let Some(bands) = analyzer.push_sample(mono) {
                                    let _ = bridge.bands_tx.send(bands);
                                }
                            }
                        }
                    }

                    let _ = capture.ReleaseBuffer(num_frames);
                }

                if got_audio {
                    silent_ticks = 0;
                } else {
                    silent_ticks = silent_ticks.saturating_add(1);
                    if silent_ticks >= 4 {
                        let _ = bridge.bands_tx.send([0.0f32; 5]);
                    }
                }

                std::thread::sleep(Duration::from_millis(16));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goertzel_detects_bass_sine_energy() {
        let sr = 48_000.0;
        let mut analyzer = GoertzelAnalyzer::new(sr);
        let mut last = [0.0f32; 5];
        for i in 0..512 {
            let t = i as f32 / sr;
            let s = (2.0 * std::f32::consts::PI * 90.0 * t).sin() * 0.8;
            if let Some(bands) = analyzer.push_sample(s) {
                last = bands;
            }
        }
        assert!(
            last[0] > 0.3,
            "expected strong 90Hz band energy, got {last:?}"
        );
        assert!(
            last[0] > last[4],
            "expected 90Hz band > 4000Hz band, got {last:?}"
        );
    }
}
