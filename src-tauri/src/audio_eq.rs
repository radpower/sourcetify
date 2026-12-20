//! Demand-driven Windows WASAPI Loopback -> 1024-pt FFT (5-band + 24-band) + Adaptive AGC SSE bridge
//! and local track change receiver (`127.0.0.1:42913`).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sourcetify_patcher::{default_stats_path, record_track_play};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{info, warn};

/// Localhost loopback port served to Spotify Desktop's `EventSource` and track reporter.
pub const EQ_BRIDGE_PORT: u16 = 42913;

/// Combined 5-band (mini-pill) and 24-band (cinema/lyrics/mini-player) spectrum snapshot.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct AudioFrame {
    pub bands: [f32; 5],
    pub bars24: [f32; 24],
}

impl Default for AudioFrame {
    fn default() -> Self {
        Self {
            bands: [0.0; 5],
            bars24: [0.0; 24],
        }
    }
}

/// Serializable status snapshot returned to the Sourcetify Studio UI.
#[derive(Debug, Clone, Serialize)]
pub struct AudioBridgeStatus {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub connected_clients: usize,
    pub capturing: bool,
}

#[derive(Debug, Deserialize)]
struct TrackReport {
    title: String,
    #[serde(default)]
    artist: String,
}

/// Shared state driving the loopback SSE server and demand-driven WASAPI thread.
pub struct AudioEqBridge {
    enabled: AtomicBool,
    running: AtomicBool,
    capturing: AtomicBool,
    shutdown: AtomicBool,
    connected_clients: AtomicUsize,
    frame_tx: watch::Sender<AudioFrame>,
    frame_rx: watch::Receiver<AudioFrame>,
    current_track: Mutex<Option<(String, String)>>,
}

impl Default for AudioEqBridge {
    fn default() -> Self {
        Self::new(true)
    }
}

impl AudioEqBridge {
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        let (frame_tx, frame_rx) = watch::channel(AudioFrame::default());
        Self {
            enabled: AtomicBool::new(enabled),
            running: AtomicBool::new(false),
            capturing: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            connected_clients: AtomicUsize::new(0),
            frame_tx,
            frame_rx,
            current_track: Mutex::new(None),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
        if !enabled {
            let _ = self.frame_tx.send(AudioFrame::default());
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
    pub fn latest_frame(&self) -> AudioFrame {
        *self.frame_rx.borrow()
    }

    #[must_use]
    pub fn current_track(&self) -> Option<(String, String)> {
        self.current_track
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn set_current_track(&self, title: String, artist: String) {
        let mut guard = self
            .current_track
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = Some((title.clone(), artist.clone()));
        drop(guard);

        if let Ok(path) = default_stats_path() {
            let _ = record_track_play(&path, &title, &artist);
        }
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

    /// Starts the `127.0.0.1:42913` SSE + track-stats server and demand-driven capture supervisor.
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
    let mut req_buf = [0u8; 2048];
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
                    Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                    Access-Control-Allow-Headers: Content-Type\r\n\
                    Content-Length: 0\r\n\
                    Connection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    if first_line.starts_with("POST /track ") {
        if let Some((_, body)) = req.split_once("\r\n\r\n")
            && body.len() <= 1024
            && let Ok(report) = serde_json::from_str::<TrackReport>(body.trim())
            && !report.title.trim().is_empty()
        {
            bridge.set_current_track(report.title, report.artist);
        }
        let resp = "HTTP/1.1 204 No Content\r\n\
                    Access-Control-Allow-Origin: *\r\n\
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
    let mut rx = bridge.frame_rx.clone();
    let mut interval = tokio::time::interval(Duration::from_millis(33)); // ~30Hz

    loop {
        interval.tick().await;
        if bridge.shutdown.load(Ordering::Relaxed) {
            break;
        }
        let frame = *rx.borrow_and_update();
        let active = bridge.enabled.load(Ordering::Relaxed);
        let mut bars24_str = String::with_capacity(144);
        for (i, &val) in frame.bars24.iter().enumerate() {
            if i > 0 {
                bars24_str.push(',');
            }
            bars24_str.push_str(&format!("{val:.3}"));
        }
        let payload = format!(
            "data: {{\"bands\":[{:.3},{:.3},{:.3},{:.3},{:.3}],\"bars24\":[{bars24_str}],\"active\":{active}}}\n\n",
            frame.bands[0], frame.bands[1], frame.bands[2], frame.bands[3], frame.bands[4]
        );
        if stream.write_all(payload.as_bytes()).await.is_err() {
            break;
        }
    }

    Ok(())
}

const FFT_SIZE: usize = 1024;
const FFT_HOP: usize = 512;

/// Pure-Rust 1024-point iterative Cooley-Tukey radix-2 FFT producing both 5-band and 24-band
/// logarithmically-spaced spectrum frames with adaptive AGC.
struct FftAnalyzer {
    sample_rate: f32,
    window: [f32; FFT_SIZE],
    filled: usize,
    since_hop: usize,
    envelope5: [f32; 5],
    envelope24: [f32; 24],
    rolling_peak: f32,
    hann: [f32; FFT_SIZE],
}

impl FftAnalyzer {
    fn new(sample_rate: f32) -> Self {
        let mut hann = [0.0f32; FFT_SIZE];
        let denom = (FFT_SIZE - 1) as f32;
        for (i, w) in hann.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / denom).cos());
        }
        Self {
            sample_rate: sample_rate.max(8000.0),
            window: [0.0; FFT_SIZE],
            filled: 0,
            since_hop: 0,
            envelope5: [0.0; 5],
            envelope24: [0.0; 24],
            rolling_peak: 0.0005,
            hann,
        }
    }

    fn push_sample(&mut self, sample: f32) -> Option<AudioFrame> {
        if self.filled < FFT_SIZE {
            self.window[self.filled] = sample;
            self.filled += 1;
            if self.filled < FFT_SIZE {
                return None;
            }
            self.since_hop = 0;
            return Some(self.compute_frame());
        }

        self.window.rotate_left(1);
        self.window[FFT_SIZE - 1] = sample;
        self.since_hop += 1;
        if self.since_hop < FFT_HOP {
            return None;
        }
        self.since_hop = 0;
        Some(self.compute_frame())
    }

    fn compute_frame(&mut self) -> AudioFrame {
        let sum_sq: f32 = self.window.iter().map(|&s| s * s).sum();
        let frame_rms = (sum_sq / FFT_SIZE as f32).sqrt();
        if frame_rms < 0.00012 {
            self.rolling_peak = (self.rolling_peak * 0.985).max(0.0005);
            for e in &mut self.envelope5 {
                *e *= 0.72;
                if *e < 0.01 {
                    *e = 0.0;
                }
            }
            for e in &mut self.envelope24 {
                *e *= 0.74;
                if *e < 0.01 {
                    *e = 0.0;
                }
            }
            return AudioFrame {
                bands: self.envelope5,
                bars24: self.envelope24,
            };
        }

        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        for i in 0..FFT_SIZE {
            re[i] = self.window[i] * self.hann[i];
        }
        fft_in_place(&mut re, &mut im);

        let bin_hz = self.sample_rate / FFT_SIZE as f32;
        let half = FFT_SIZE / 2;
        let band5_ranges: [(f32, f32, f32); 5] = [
            (45.0, 140.0, 1.00),
            (140.0, 380.0, 1.08),
            (380.0, 1000.0, 1.25),
            (1000.0, 2800.0, 1.5),
            (2800.0, 9000.0, 1.8),
        ];

        let mut raw5 = [0.0f32; 5];
        let mut frame_peak = 0.0f32;
        for (idx, &(f_lo, f_hi, boost)) in band5_ranges.iter().enumerate() {
            let k_lo = ((f_lo / bin_hz).floor() as usize).clamp(1, half - 1);
            let k_hi = ((f_hi / bin_hz).ceil() as usize).clamp(k_lo + 1, half);
            let mut acc = 0.0f32;
            for k in k_lo..k_hi {
                acc += re[k] * re[k] + im[k] * im[k];
            }
            let rms = (acc / (k_hi - k_lo) as f32).sqrt() / (FFT_SIZE as f32 * 0.25);
            let v = rms * boost;
            raw5[idx] = v;
            if v > frame_peak {
                frame_peak = v;
            }
        }

        let mut raw24 = [0.0f32; 24];
        let f_min = 45.0f32;
        let f_max = 12_000.0f32;
        let ratio_total = f_max / f_min;
        for (idx, slot) in raw24.iter_mut().enumerate() {
            let t0 = idx as f32 / 24.0;
            let t1 = (idx + 1) as f32 / 24.0;
            let f_lo = f_min * ratio_total.powf(t0);
            let f_hi = f_min * ratio_total.powf(t1);
            let k_lo = ((f_lo / bin_hz).floor() as usize).clamp(1, half - 1);
            let k_hi = ((f_hi / bin_hz).ceil() as usize).clamp(k_lo + 1, half);
            let mut acc = 0.0f32;
            for k in k_lo..k_hi {
                acc += re[k] * re[k] + im[k] * im[k];
            }
            let rms = (acc / (k_hi - k_lo) as f32).sqrt() / (FFT_SIZE as f32 * 0.25);
            let boost = 1.0 + t0 * 1.15;
            let v = rms * boost;
            *slot = v;
            if v > frame_peak {
                frame_peak = v;
            }
        }

        self.rolling_peak = (self.rolling_peak * 0.992).max(frame_peak).max(0.0005);

        for (idx, &val) in raw5.iter().enumerate() {
            let shaped = (val / self.rolling_peak).clamp(0.0, 1.0).sqrt();
            let prev = self.envelope5[idx];
            self.envelope5[idx] = if shaped > prev {
                prev + (shaped - prev) * 0.68
            } else {
                prev * 0.76
            }
            .clamp(0.0, 1.0);
        }

        for (idx, &val) in raw24.iter().enumerate() {
            let shaped = (val / self.rolling_peak).clamp(0.0, 1.0).sqrt();
            let prev = self.envelope24[idx];
            self.envelope24[idx] = if shaped > prev {
                prev + (shaped - prev) * 0.65
            } else {
                prev * 0.78
            }
            .clamp(0.0, 1.0);
        }

        AudioFrame {
            bands: self.envelope5,
            bars24: self.envelope24,
        }
    }
}

fn fft_in_place(re: &mut [f32; FFT_SIZE], im: &mut [f32; FFT_SIZE]) {
    let n = FFT_SIZE;
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let angle = -2.0 * std::f32::consts::PI / len as f32;
        let wlen_re = angle.cos();
        let wlen_im = angle.sin();
        let mut i = 0usize;
        while i < n {
            let mut w_re = 1.0f32;
            let mut w_im = 0.0f32;
            for k in 0..half {
                let u_idx = i + k;
                let v_idx = u_idx + half;
                let u_re = re[u_idx];
                let u_im = im[u_idx];
                let v_re = re[v_idx] * w_re - im[v_idx] * w_im;
                let v_im = re[v_idx] * w_im + im[v_idx] * w_re;
                re[u_idx] = u_re + v_re;
                im[u_idx] = u_im + v_im;
                re[v_idx] = u_re - v_re;
                im[v_idx] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
            }
            i += len;
        }
        len <<= 1;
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
        let _ = bridge.frame_tx.send(AudioFrame::default());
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

            let init_res = audio_client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                400_000,
                0,
                mix_format_ptr,
                None,
            );
            CoTaskMemFree(Some(mix_format_ptr.cast()));
            init_res?;

            let capture: IAudioCaptureClient = audio_client.GetService()?;
            audio_client.Start()?;

            let mut analyzer = FftAnalyzer::new(sample_rate);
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
                                if let Some(out) = analyzer.push_sample(sum / channels as f32) {
                                    let _ = bridge.frame_tx.send(out);
                                }
                            }
                        } else if is_pcm16 {
                            let slice = std::slice::from_raw_parts(
                                data_ptr.cast::<i16>(),
                                frames * channels,
                            );
                            for frame in slice.chunks_exact(channels) {
                                let sum: f32 = frame.iter().map(|&s| f32::from(s) / 32768.0).sum();
                                if let Some(out) = analyzer.push_sample(sum / channels as f32) {
                                    let _ = bridge.frame_tx.send(out);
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
                        let _ = bridge.frame_tx.send(AudioFrame::default());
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
    fn fft_detects_bass_and_quiet_volume_with_agc() {
        let sr = 48_000.0;
        let mut analyzer = FftAnalyzer::new(sr);
        let mut last = AudioFrame::default();
        for i in 0..4096 {
            let t = i as f32 / sr;
            let s = (2.0 * std::f32::consts::PI * 90.0 * t).sin() * 0.005;
            if let Some(frame) = analyzer.push_sample(s) {
                last = frame;
            }
        }
        assert!(last.bands[0] > 0.45, "got {:?}", last.bands);
        assert!(last.bands[0] > last.bands[4], "got {:?}", last.bands);
        assert!(last.bars24.iter().copied().fold(0.0f32, f32::max) > 0.45);

        for _ in 0..16_384 {
            if let Some(frame) = analyzer.push_sample(0.0) {
                last = frame;
            }
        }
        assert!(last.bands[0] < 0.05 && last.bands[4] < 0.05);
    }
}
