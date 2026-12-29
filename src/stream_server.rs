use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Lightweight loopback HTTP/1.1 Range-request streaming server.
/// Requires a random per-session token (`/stream/{token}/{id}`) so other
/// local programs cannot guess sequential file IDs (S11).
#[derive(Clone)]
pub struct StreamServer {
    port: u16,
    token: String,
    files: Arc<Mutex<HashMap<String, PathBuf>>>,
}

fn generate_session_token() -> String {
    let mut h1 = RandomState::new().build_hasher();
    let mut h2 = RandomState::new().build_hasher();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    h1.write_u128(nanos);
    h1.write_u32(std::process::id());
    h2.write_u128(nanos.rotate_left(37));
    h2.write_usize(&h1 as *const _ as usize);
    format!("{:016x}{:016x}", h1.finish(), h2.finish())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

impl StreamServer {
    pub fn start() -> Option<Self> {
        let std_listener = std::net::TcpListener::bind("127.0.0.1:0").ok()?;
        std_listener.set_nonblocking(true).ok()?;
        let port = std_listener.local_addr().ok()?.port();
        let token = generate_session_token();
        let token_clone = token.clone();
        let files: Arc<Mutex<HashMap<String, PathBuf>>> = Arc::new(Mutex::new(HashMap::new()));
        let files_clone = Arc::clone(&files);

        std::thread::Builder::new()
            .name("nuva-stream-proxy".to_string())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_io()
                    .enable_time()
                    .build()
                else {
                    return;
                };
                rt.block_on(async move {
                    let Ok(listener) = TcpListener::from_std(std_listener) else {
                        return;
                    };
                    loop {
                        let Ok((stream, _)) = listener.accept().await else {
                            continue;
                        };
                        let map = Arc::clone(&files_clone);
                        let tok = token_clone.clone();
                        tokio::spawn(async move {
                            let _ = handle_connection(stream, map, tok).await;
                        });
                    }
                });
            })
            .ok()?;

        Some(Self { port, token, files })
    }

    pub fn register_file(&self, id: usize, path: PathBuf) -> String {
        let key = format!("{id}");
        if let Ok(mut guard) = self.files.lock() {
            guard.insert(key.clone(), path);
        }
        format!("http://127.0.0.1:{}/stream/{}/{key}", self.port, self.token)
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    files: Arc<Mutex<HashMap<String, PathBuf>>>,
    expected_token: String,
) -> std::io::Result<()> {
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    if method != "GET" && method != "HEAD" {
        let resp = "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    let Some(rest) = path.strip_prefix("/stream/") else {
        let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    };
    let Some((provided_token, id)) = rest.split_once('/') else {
        let resp = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    };
    if !constant_time_eq(provided_token.as_bytes(), expected_token.as_bytes()) {
        let resp = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    let file_path = files
        .lock()
        .ok()
        .and_then(|map| map.get(id).cloned());
    let Some(file_path) = file_path else {
        let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    };

    let mut range_header: Option<&str> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("range") {
                range_header = Some(v.trim());
                break;
            }
        }
    }

    let mut file = tokio::fs::File::open(&file_path).await?;
    let total_len = file.metadata().await?.len();
    let mime = guess_mime(&file_path);

    let (start, end, is_partial) = parse_range(range_header, total_len);
    let len = if total_len == 0 { 0 } else { end - start + 1 };

    let header = if is_partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\n\
             Content-Type: {mime}\r\n\
             Accept-Ranges: bytes\r\n\
             Content-Range: bytes {start}-{end}/{total_len}\r\n\
             Content-Length: {len}\r\n\
             Connection: close\r\n\r\n"
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: {mime}\r\n\
             Accept-Ranges: bytes\r\n\
             Content-Length: {len}\r\n\
             Connection: close\r\n\r\n"
        )
    };
    stream.write_all(header.as_bytes()).await?;

    if method == "HEAD" || len == 0 {
        return Ok(());
    }

    file.seek(SeekFrom::Start(start)).await?;
    let mut remaining = len;
    let mut chunk = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = remaining.min(chunk.len() as u64) as usize;
        let read = file.read(&mut chunk[..to_read]).await?;
        if read == 0 {
            break;
        }
        stream.write_all(&chunk[..read]).await?;
        remaining -= read as u64;
    }
    Ok(())
}

fn parse_range(header: Option<&str>, total_len: u64) -> (u64, u64, bool) {
    if total_len == 0 {
        return (0, 0, false);
    }
    let Some(h) = header else {
        return (0, total_len - 1, false);
    };
    let Some(spec) = h.strip_prefix("bytes=") else {
        return (0, total_len - 1, false);
    };
    let first = spec.split(',').next().unwrap_or("").trim();
    let Some((a, b)) = first.split_once('-') else {
        return (0, total_len - 1, false);
    };
    let start = if a.is_empty() {
        let suffix = b.parse::<u64>().unwrap_or(0);
        total_len.saturating_sub(suffix)
    } else {
        a.parse::<u64>().unwrap_or(0).min(total_len - 1)
    };
    let end = if b.is_empty() || a.is_empty() {
        total_len - 1
    } else {
        b.parse::<u64>().unwrap_or(total_len - 1).min(total_len - 1)
    };
    (start, end.max(start), true)
}

fn guess_mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("mp4") => "video/mp4",
        Some("mov") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("flac") => "audio/flac",
        Some("ogg") => "audio/ogg",
        Some("m4a") => "audio/mp4",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}
