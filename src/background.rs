use std::fs;

use axum::body::Body;
use axum::extract::{Multipart, multipart::MultipartError};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

const BACKGROUND_PATH: &str = "/var/lib/dashing/background";
const BACKGROUND_BAK_PATH: &str = "/var/lib/dashing/background.bak";

pub const MAX_BACKGROUND_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_MULTIPART_BODY: usize = MAX_BACKGROUND_BYTES + 1024 * 1024;

const SUCCESS_HTML: &str = r#"<script>document.body.style.backgroundImage = `url('/background?t=${Date.now()}')`</script>"#;
const FALLBACK_HTML: &str = "<p>New background not set, falling back</p>";
const TOO_LARGE_HTML: &str = "<p>New background not set: file is larger than 10 MiB</p>";

fn notify(html: &str) -> Response {
    (StatusCode::OK, Html(html.to_string())).into_response()
}

fn multipart_error(e: &MultipartError) -> Response {
    eprintln!("[ERROR] Multipart error: {} ({:?})", e, e.status());
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        notify(TOO_LARGE_HTML)
    } else {
        notify(FALLBACK_HTML)
    }
}

/// Return the file's mtime as a cache-bust token, or empty string if the file is absent.
pub fn bg_token() -> String {
    fs::metadata(BACKGROUND_PATH)
        .ok()
        .and_then(|m| m.modified().ok())
        .map(|mt| {
            mt.duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis().to_string())
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

pub async fn get_background() -> impl IntoResponse {
    let paths = [BACKGROUND_PATH, BACKGROUND_BAK_PATH];

    for path in &paths {
        if let Ok(data) = fs::read(path) {
            return (StatusCode::OK, Body::from(data)).into_response();
        }
    }

    (StatusCode::NOT_FOUND, "No background image available").into_response()
}

pub async fn save_background(mut multipart: Multipart) -> Response {
    let field = match multipart.next_field().await {
        Ok(Some(field)) => field,
        Ok(None) => return notify(FALLBACK_HTML),
        Err(e) => return multipart_error(&e),
    };

    let bytes = match field.bytes().await {
        Ok(bytes) if bytes.len() <= MAX_BACKGROUND_BYTES => bytes,
        Ok(_) => return notify(TOO_LARGE_HTML),
        Err(e) => return multipart_error(&e),
    };

    if let Err(e) = fs::rename(BACKGROUND_PATH, BACKGROUND_BAK_PATH) {
        if e.kind() != std::io::ErrorKind::NotFound {
            eprintln!("[WARN] Failed to rotate background: {}", e);
        }
    }

    match fs::write(BACKGROUND_PATH, &bytes) {
        Ok(()) => notify(SUCCESS_HTML),
        Err(e) => {
            eprintln!("[ERROR] Failed to write background: {}", e);
            notify(FALLBACK_HTML)
        }
    }
}
