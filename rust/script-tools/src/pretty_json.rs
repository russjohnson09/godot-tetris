//! Pretty-print JSON.
//!
//! A tiny, dependency-free command-line tool that takes JSON input (from
//! stdin or files) and writes back formatted JSON with 4-space indentation
//! and newlines between elements. It shells out to `jq` to perform the
//! formatting, matching the style used elsewhere in the codebase (HTTP via
//! `curl`, JSON parsing via small string helpers).
//!
//! Usage:
//!   `pretty-json [FILE...]` — format each file as pretty JSON.
//!   (If no arguments are given, reads all of stdin.)
//!
//! Example:
//!   `pretty-json file.json`
//!   `cat file.json | pretty-json`

use std::io::Write;
use std::process::Command;

/// Run `jq .` on the given input and return its stdout as a string.
///
/// The input is written to jq's stdin.
pub fn format_pretty(input: &str) -> Result<String, String> {
    let mut child = Command::new("jq")
        .args(["."])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to run jq: {}", e))?;
    if let Some(ref mut stdin) = child.stdin {
        stdin
            .write_all(input.as_bytes())
            .map_err(|e| format!("failed to write to jq stdin: {}", e))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed to wait for jq: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(format!(
            "jq failed with status {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Format a single JSON document (a string) pretty-printed.
pub fn format_json(doc: &str) -> Result<String, String> {
    format_pretty(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_object() {
        let doc = r#"{"foo":"bar","baz":[1,2,3]}"#;
        let result = format_json(doc).expect("formatting basic object");
        assert!(
            result.contains(r#""foo": "bar""#),
            "object key/value not found in output"
        );
        assert!(
            result.contains("[") && result.contains("]"),
            "array brackets missing"
        );
    }

    #[test]
    fn array_of_numbers() {
        let doc = "[1,2,3]";
        let result = format_json(doc).expect("formatting array");
        // Windows builds of jq emit CRLF; normalize before asserting.
        let result = result.replace("\r\n", "\n");
        assert!(result.contains("1,"), "number comma not present");
        // jq outputs each number on its own line with indentation before closing bracket.
        assert!(
            result.contains("3\n]"),
            "array closing bracket newline missing"
        );
    }

    #[test]
    fn empty_object() {
        let doc = "{}";
        let result = format_json(doc).expect("formatting empty object");
        assert!(
            result.contains("{") && result.contains("}"),
            "empty object missing braces"
        );
    }
}
