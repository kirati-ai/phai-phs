//! Files of `public/`, sent as they are (docs/phs.md 1), never outside it (8).

use std::path::{Path, PathBuf};

/// The media type for a file's name (the common ones of a web site; others are bytes).
pub fn content_type(path: &Path) -> &'static str {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "txt" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "pdf" => "application/pdf",
        "wasm" => "application/wasm",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

/// The file of `public/` a decoded path names, if there is one and it may be sent. Refused: a
/// part beginning with `.` (`.env`, `.git`), one Windows reads otherwise (`a:b` streams, `con`,
/// a trailing dot or space), and anything whose real place (after links) is outside `public/`.
pub fn public_file(public: &Path, path: &str) -> Option<PathBuf> {
    let mut full = public.to_path_buf();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        if !part_ok(part) {
            return None;
        }
        full.push(part);
    }
    if full == public {
        return None;
    }
    let meta = std::fs::metadata(&full).ok()?;
    if !meta.is_file() {
        return None;
    }
    let real = full.canonicalize().ok()?;
    let root = public.canonicalize().ok()?;
    real.starts_with(&root).then_some(full)
}

fn part_ok(part: &str) -> bool {
    if part.starts_with('.') || part.ends_with(['.', ' ']) || part.contains([':', '*', '?', '"', '<', '>', '|']) {
        return false;
    }
    let stem = part.split('.').next().unwrap_or("").to_ascii_lowercase();
    !matches!(stem.as_str(), "con" | "prn" | "aux" | "nul" | "com1" | "com2" | "com3" | "com4" | "lpt1" | "lpt2" | "lpt3")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_inside_public() {
        let dir = std::env::temp_dir().join(format!("phs-files-{}", std::process::id()));
        let public = dir.join("public");
        std::fs::create_dir_all(public.join("css")).unwrap();
        std::fs::write(public.join("css/site.css"), "p{}").unwrap();
        std::fs::write(public.join("ไผ่.txt"), "x").unwrap();
        std::fs::write(public.join(".env"), "SECRET").unwrap();
        std::fs::write(dir.join("secret.txt"), "no").unwrap();
        assert!(public_file(&public, "/css/site.css").is_some());
        assert!(public_file(&public, "/ไผ่.txt").is_some());
        for bad in ["/.env", "/css", "/", "/nope.css", "/css/site.css.", "/con.txt", "/site.css:stream", "/css/site.css "] {
            assert!(public_file(&public, bad).is_none(), "{bad}");
        }
        assert_eq!(content_type(Path::new("a/B.CSS")), "text/css; charset=utf-8");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
