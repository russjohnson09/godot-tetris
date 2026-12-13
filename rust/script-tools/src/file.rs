//! File validation for `send-slack-file`.
//!
//! Mirrors `is_supported_file` in the bash script: only images,
//! videos and zips are supported, and files must be non-empty.

use std::path::{Path, PathBuf};

/// Return true if `name` has an extension Slack accepts for upload.
pub fn is_supported_extension(name: &str) -> bool {
    let ext = match name.rfind('.') {
        Some(idx) => name[idx + 1..].to_lowercase(),
        None => return false,
    };
    matches!(
        ext.as_str(),
        "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "bmp"
            | "svg"
            | "avif"
            | "tif"
            | "tiff"
            | "ico"
            | "mp4"
            | "mov"
            | "webm"
            | "mkv"
            | "avi"
            | "m4v"
            | "mpg"
            | "mpeg"
            | "3gp"
            | "zip"
    )
}

/// Return true if the path exists, is a regular file, is non-empty,
/// and has a supported extension.
pub fn is_supported_file(path: &Path) -> bool {
    let name = match path.file_name().and_then(|n| n.to_str()) {
        Some(n) => n.to_string(),
        None => return false,
    };
    if !is_supported_extension(&name) {
        return false;
    }
    match std::fs::metadata(path) {
        Ok(md) => md.is_file() && md.len() > 0,
        Err(_) => false,
    }
}

/// Basename of a path as a String (empty if it has none).
pub fn basename_string(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Convenience for building a `PathBuf` from a `&str` (tests).
pub fn path_from_str(s: &str) -> PathBuf {
    PathBuf::from(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_extensions() {
        for ext in ["png", "JPG", "Mp4", "zip", "svg"] {
            let name = format!("file.{}", ext);
            assert!(is_supported_extension(&name), "{} should be supported", name);
        }
    }

    #[test]
    fn unsupported_extensions() {
        for name in ["file.txt", "file", "file.tar", "file.pdf"] {
            assert!(!is_supported_extension(name), "{} should be unsupported", name);
        }
    }

    #[test]
    fn extension_is_case_insensitive_and_after_last_dot() {
        assert!(is_supported_extension("archive.tar.ZIP"));
        assert!(is_supported_extension("a.b.c.png"));
        assert!(!is_supported_extension("noext"));
    }

    #[test]
    fn unsupported_file_missing_or_empty() {
        assert!(!is_supported_file(Path::new("/nonexistent/image.png")));
        assert!(!is_supported_file(Path::new("file.txt")));
    }
}
