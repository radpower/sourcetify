use std::net::SocketAddr;
use std::time::Duration;

use sourcetify_core::{Result, SourcetifyError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use url::Url;

/// Maximum HTTP request header size accepted on the loopback callback socket.
const MAX_REQUEST_BYTES: usize = 16 * 1024;

/// Per-connection read timeout so stale preconnected sockets do not linger.
const SOCKET_READ_TIMEOUT: Duration = Duration::from_secs(2);

/// Maximum concurrent loopback connections kept in flight while awaiting `/callback`.
const MAX_CONCURRENT_CONNECTIONS: usize = 16;

/// Result of a validated OAuth2 loopback redirect callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallbackResult {
    pub code: String,
    pub state: String,
}

/// Parsed outcome of a single HTTP request received by the loopback listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallbackOutcome {
    /// Non-callback path (such as `/favicon.ico`); send 404 and keep waiting.
    IgnorePath(String),
    /// Validated authorization `code` and matching CSRF `state`.
    Success(CallbackResult),
}

/// Binds a loopback TCP listener on `bind_addr` and awaits a single OAuth2 callback.
pub async fn listen_for_callback(
    bind_addr: SocketAddr,
    expected_path: &str,
    expected_state: &str,
    timeout: Duration,
) -> Result<CallbackResult> {
    let (_cancel_tx, cancel_rx) = watch::channel(false);
    listen_for_callback_cancellable(bind_addr, expected_path, expected_state, timeout, cancel_rx)
        .await
}

/// Binds a loopback TCP listener on `bind_addr` and awaits an OAuth2 callback with cooperative cancellation.
pub async fn listen_for_callback_cancellable(
    bind_addr: SocketAddr,
    expected_path: &str,
    expected_state: &str,
    timeout: Duration,
    cancel_rx: watch::Receiver<bool>,
) -> Result<CallbackResult> {
    if *cancel_rx.borrow() {
        return Err(SourcetifyError::CancelledOrTimeout(
            "Spotify login cancelled".to_owned(),
        ));
    }

    let listener = TcpListener::bind(bind_addr).await.map_err(|err| {
        if err.kind() == std::io::ErrorKind::AddrInUse {
            SourcetifyError::Auth(format!(
                "OAuth callback port {} on {} is already in use by another process or active login attempt. Close the conflicting listener and try again.",
                bind_addr.port(),
                bind_addr.ip()
            ))
        } else {
            SourcetifyError::Auth(format!(
                "Failed to bind OAuth callback listener on {bind_addr}: {err}"
            ))
        }
    })?;

    await_callback_cancellable(listener, expected_path, expected_state, timeout, cancel_rx).await
}

/// Awaits an OAuth2 callback on an already-bound [`TcpListener`] with graceful timeout.
pub async fn await_callback(
    listener: TcpListener,
    expected_path: &str,
    expected_state: &str,
    timeout: Duration,
) -> Result<CallbackResult> {
    let (_cancel_tx, cancel_rx) = watch::channel(false);
    await_callback_cancellable(listener, expected_path, expected_state, timeout, cancel_rx).await
}

/// Awaits an OAuth2 callback on an already-bound [`TcpListener`] with timeout and cancellation.
pub async fn await_callback_cancellable(
    listener: TcpListener,
    expected_path: &str,
    expected_state: &str,
    timeout: Duration,
    mut cancel_rx: watch::Receiver<bool>,
) -> Result<CallbackResult> {
    if *cancel_rx.borrow_and_update() {
        return Err(SourcetifyError::CancelledOrTimeout(
            "Spotify login cancelled".to_owned(),
        ));
    }

    let deadline = tokio::time::Instant::now() + timeout;
    let sleep = tokio::time::sleep_until(deadline);
    tokio::pin!(sleep);

    let mut connections: JoinSet<Result<Option<CallbackResult>>> = JoinSet::new();
    let mut cancel_active = true;
    let expected_path = expected_path.to_owned();
    let expected_state = expected_state.to_owned();

    loop {
        tokio::select! {
            biased;
            res = cancel_rx.changed(), if cancel_active => {
                match res {
                    Ok(()) if *cancel_rx.borrow() => {
                        return Err(SourcetifyError::CancelledOrTimeout(
                            "Spotify login cancelled".to_owned(),
                        ));
                    }
                    Ok(()) => {}
                    Err(_) => {
                        cancel_active = false;
                    }
                }
            }
            () = &mut sleep => {
                return Err(SourcetifyError::CancelledOrTimeout(
                    "Timed out waiting for Spotify OAuth2 callback".to_owned(),
                ));
            }
            accepted = listener.accept() => {
                let (mut stream, _peer_addr) = accepted.map_err(|err| {
                    SourcetifyError::Auth(format!("Failed accepting OAuth callback connection: {err}"))
                })?;

                if connections.len() >= MAX_CONCURRENT_CONNECTIONS {
                    let _ = connections.join_next().await;
                }

                let path = expected_path.clone();
                let state = expected_state.clone();
                connections.spawn(async move {
                    handle_connection(&mut stream, &path, &state).await
                });
            }
            Some(joined) = connections.join_next(), if !connections.is_empty() => {
                match joined {
                    Ok(Ok(Some(result))) => return Ok(result),
                    Ok(Ok(None)) => continue,
                    Ok(Err(err)) => return Err(err),
                    Err(join_err) => {
                        tracing::debug!("Callback connection task exited abnormally: {join_err}");
                    }
                }
            }
        }
    }
}

async fn handle_connection(
    stream: &mut TcpStream,
    expected_path: &str,
    expected_state: &str,
) -> Result<Option<CallbackResult>> {
    let request_bytes = match read_http_head(stream).await {
        Ok(bytes) if bytes.is_empty() => return Ok(None),
        Ok(bytes) => bytes,
        Err(err) => {
            tracing::debug!("Ignoring incomplete loopback socket read: {err}");
            return Ok(None);
        }
    };

    let raw_request = String::from_utf8_lossy(&request_bytes);
    let target = match classify_request_line(&raw_request) {
        RequestLineKind::Get(target) => target,
        RequestLineKind::NonGet(method) => {
            tracing::debug!("Ignoring non-GET probe '{method}' on OAuth callback listener");
            let _ = write_html_response(
                stream,
                "405 Method Not Allowed",
                &error_html(
                    "Method Not Allowed",
                    "Waiting for GET OAuth2 redirect callback.",
                ),
            )
            .await;
            return Ok(None);
        }
        RequestLineKind::Malformed(reason) => {
            tracing::debug!("Ignoring malformed probe on OAuth callback listener: {reason}");
            let _ = write_html_response(
                stream,
                "400 Bad Request",
                &error_html("Invalid Request", &reason),
            )
            .await;
            return Ok(None);
        }
    };

    match validate_callback_target(&target, expected_path, expected_state) {
        Ok(CallbackOutcome::IgnorePath(_)) => {
            let _ = write_html_response(
                stream,
                "404 Not Found",
                &error_html("Not Found", "Waiting for Spotify OAuth callback."),
            )
            .await;
            Ok(None)
        }
        Ok(CallbackOutcome::Success(result)) => {
            let _ = write_html_response(stream, "200 OK", &success_html()).await;
            Ok(Some(result))
        }
        Err(err) => {
            let _ = write_html_response(
                stream,
                "400 Bad Request",
                &error_html("Authentication Failed", &err.to_string()),
            )
            .await;
            Err(err)
        }
    }
}

async fn read_http_head(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];

    loop {
        let read_res = tokio::time::timeout(SOCKET_READ_TIMEOUT, stream.read(&mut chunk))
            .await
            .map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::TimedOut, "callback read timed out")
            })?;
        let n = read_res?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() >= MAX_REQUEST_BYTES {
            break;
        }
    }

    Ok(buf)
}

enum RequestLineKind {
    Get(String),
    NonGet(String),
    Malformed(String),
}

fn classify_request_line(raw_request: &str) -> RequestLineKind {
    let Some(first_line) = raw_request
        .lines()
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    else {
        return RequestLineKind::Malformed("Empty HTTP request on callback listener".to_owned());
    };

    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    let version = parts.next().unwrap_or_default();

    if target.is_empty() || !version.starts_with("HTTP/") {
        return RequestLineKind::Malformed(
            "Malformed HTTP request line on OAuth callback".to_owned(),
        );
    }

    if !method.eq_ignore_ascii_case("GET") {
        return RequestLineKind::NonGet(method.to_owned());
    }

    RequestLineKind::Get(target.to_owned())
}

/// Parses the HTTP request-line target (e.g. `/callback?code=abc&state=xyz`).
pub fn parse_callback_request_line(raw_request: &str) -> Result<String> {
    match classify_request_line(raw_request) {
        RequestLineKind::Get(target) => Ok(target),
        RequestLineKind::NonGet(method) => Err(SourcetifyError::Auth(format!(
            "Unsupported HTTP method '{method}' on OAuth callback"
        ))),
        RequestLineKind::Malformed(reason) => Err(SourcetifyError::Auth(reason)),
    }
}

/// Validates the parsed callback URL path, OAuth `error`, `code`, and CSRF `state`.
pub fn validate_callback_target(
    target: &str,
    expected_path: &str,
    expected_state: &str,
) -> Result<CallbackOutcome> {
    let synthetic = if target.starts_with("http://") || target.starts_with("https://") {
        target.to_owned()
    } else if target.starts_with('/') {
        format!("http://127.0.0.1{target}")
    } else {
        format!("http://127.0.0.1/{target}")
    };

    let parsed = Url::parse(&synthetic).map_err(|err| {
        SourcetifyError::Auth(format!("Malformed OAuth callback target '{target}': {err}"))
    })?;

    if parsed.path() != expected_path {
        return Ok(CallbackOutcome::IgnorePath(parsed.path().to_owned()));
    }

    let mut code: Option<String> = None;
    let mut state: Option<String> = None;
    let mut oauth_error: Option<String> = None;
    let mut oauth_error_desc: Option<String> = None;

    for (key, value) in parsed.query_pairs() {
        match key.as_ref() {
            "code" => code = Some(value.into_owned()),
            "state" => state = Some(value.into_owned()),
            "error" => oauth_error = Some(value.into_owned()),
            "error_description" => oauth_error_desc = Some(value.into_owned()),
            _ => {}
        }
    }

    if let Some(err_code) = oauth_error {
        let detail = oauth_error_desc
            .filter(|d| !d.is_empty())
            .map(|d| format!("{err_code}: {d}"))
            .unwrap_or(err_code);
        return Err(SourcetifyError::Auth(format!(
            "Spotify authorization rejected ({detail})"
        )));
    }

    let returned_state = state.filter(|s| !s.is_empty()).ok_or_else(|| {
        SourcetifyError::Auth("Missing CSRF 'state' parameter on OAuth callback".to_owned())
    })?;

    if !constant_time_eq(returned_state.as_bytes(), expected_state.as_bytes()) {
        return Err(SourcetifyError::Auth(
            "CSRF state mismatch on OAuth callback".to_owned(),
        ));
    }

    let auth_code = code.filter(|c| !c.is_empty()).ok_or_else(|| {
        SourcetifyError::Auth("Missing authorization 'code' parameter on OAuth callback".to_owned())
    })?;

    Ok(CallbackOutcome::Success(CallbackResult {
        code: auth_code,
        state: returned_state,
    }))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn write_html_response(
    stream: &mut TcpStream,
    status: &str,
    body_html: &str,
) -> std::io::Result<()> {
    let body_bytes = body_html.as_bytes();
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body_bytes.len()
    );
    stream.write_all(header.as_bytes()).await?;
    stream.write_all(body_bytes).await?;
    stream.flush().await?;
    let _ = stream.shutdown().await;
    Ok(())
}

fn success_html() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Sourcetify — Signed In</title>
  <style>
    body {
      margin: 0;
      min-height: 100vh;
      display: grid;
      place-items: center;
      background: #0d0f12;
      color: #f3f5f8;
      font-family: "Segoe UI", Inter, system-ui, sans-serif;
    }
    .card {
      max-width: 420px;
      padding: 32px;
      border-radius: 16px;
      background: #161a20;
      border: 1px solid #262c36;
      text-align: center;
    }
    .badge {
      display: inline-block;
      padding: 6px 12px;
      border-radius: 999px;
      background: rgba(29, 215, 118, 0.16);
      color: #2ce685;
      font-size: 12px;
      font-weight: 600;
      letter-spacing: 0.04em;
      text-transform: uppercase;
      margin-bottom: 16px;
    }
    h1 { margin: 0 0 10px; font-size: 22px; }
    p { margin: 0; color: #9aa4b2; font-size: 14px; line-height: 1.5; }
  </style>
</head>
<body>
  <main class="card">
    <div class="badge">Authentication Complete</div>
    <h1>Signed in to Sourcetify</h1>
    <p>You may now close this browser tab and return to the Sourcetify desktop app.</p>
  </main>
</body>
</html>"#
        .to_owned()
}

fn error_html(title: &str, message: &str) -> String {
    let escaped_title = escape_html(title);
    let escaped_message = escape_html(message);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Sourcetify — {escaped_title}</title>
  <style>
    body {{
      margin: 0;
      min-height: 100vh;
      display: grid;
      place-items: center;
      background: #0d0f12;
      color: #f3f5f8;
      font-family: "Segoe UI", Inter, system-ui, sans-serif;
    }}
    .card {{
      max-width: 440px;
      padding: 32px;
      border-radius: 16px;
      background: #161a20;
      border: 1px solid #3d242a;
      text-align: center;
    }}
    h1 {{ margin: 0 0 10px; font-size: 20px; color: #ff6b7a; }}
    p {{ margin: 0; color: #9aa4b2; font-size: 14px; line-height: 1.5; }}
  </style>
</head>
<body>
  <main class="card">
    <h1>{escaped_title}</h1>
    <p>{escaped_message}</p>
  </main>
</body>
</html>"#
    )
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}
