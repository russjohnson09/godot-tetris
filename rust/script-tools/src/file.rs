//! File validation for `send-slack-file`.
//!
//! Only images, videos, zips and plain-text (`.txt`) files are
//! supported, and files must be non-empty. `.txt` was added after
//! testing showed a plain `hello.txt` was rejected locally
//! ("Unsupported file type") before Slack was ever contacted,
//! even though Slack's upload API accepts text files.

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
            | "txt"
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
        for ext in ["png", "JPG", "Mp4", "zip", "svg", "txt"] {
            let name = format!("file.{}", ext);
            assert!(
                is_supported_extension(&name),
                "{} should be supported",
                name
            );
        }
    }

    #[test]
    fn text_files_are_supported() {
        // Regression test: `send-slack-file hello.txt` used to fail
        // with "Unsupported file type (want an image, video, or zip)".
        assert!(is_supported_extension("hello.txt"));
        assert!(is_supported_extension("notes.TXT"));
    }

    #[test]
    fn unsupported_extensions() {
        for name in ["file", "file.tar", "file.pdf"] {
            assert!(
                !is_supported_extension(name),
                "{} should be unsupported",
                name
            );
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
        assert!(!is_supported_file(Path::new("/nonexistent/hello.txt")));
        assert!(!is_supported_file(Path::new("file.pdf")));
    }
}
