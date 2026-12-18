//! GitPulse v3.0 Fast Rust Core Engine
//! Optional native JNI/CDYLIB module for high-speed ZIP path normalization,
//! junk filtering, and repository indexing.

pub fn is_junk_entry(path: &str) -> bool {
    path.starts_with("__MACOSX/")
        || path.ends_with(".DS_Store")
        || path.ends_with("Thumbs.db")
        || path.ends_with('/')
}

pub fn sanitize_zip_path(raw: &str, strip_root: bool) -> String {
    let clean = raw.trim_start_matches('/');
    if strip_root {
        clean
            .split_once('/')
            .map(|(_, rest)| rest)
            .unwrap_or(clean)
            .to_string()
    } else {
        clean.to_string()
    }
}

pub fn filter_and_normalize(entries: &[&str], strip_root: bool) -> Vec<String> {
    entries
        .iter()
        .filter(|p| !is_junk_entry(p))
        .map(|p| sanitize_zip_path(p, strip_root))
        .collect()
}
