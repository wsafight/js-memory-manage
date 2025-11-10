use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Check if a path exists and is a file
pub fn validate_file_path(path: &str) -> Result<PathBuf> {
    let path_buf = PathBuf::from(path);

    if !path_buf.exists() {
        anyhow::bail!("File does not exist: {}", path);
    }

    if !path_buf.is_file() {
        anyhow::bail!("Path is not a file: {}", path);
    }

    Ok(path_buf)
}

/// Read file contents
pub fn read_file(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("Failed to read file: {}", path.display()))
}

/// Check if file is a JavaScript file
pub fn is_javascript_file(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        matches!(
            ext.to_str(),
            Some("js") | Some("mjs") | Some("cjs") | Some("jsx")
        )
    } else {
        false
    }
}

/// Format file size in human-readable format
pub fn format_size(bytes: usize) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_index])
}

/// Format number with thousands separator
pub fn format_number(num: usize) -> String {
    let num_str = num.to_string();
    let mut result = String::new();
    let mut count = 0;

    for ch in num_str.chars().rev() {
        if count > 0 && count % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
        count += 1;
    }

    result.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(500), "500.00 B");
        assert_eq!(format_size(1024), "1.00 KB");
        assert_eq!(format_size(1048576), "1.00 MB");
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(1000), "1,000");
        assert_eq!(format_number(1234567), "1,234,567");
    }

    #[test]
    fn test_is_javascript_file() {
        assert!(is_javascript_file(Path::new("test.js")));
        assert!(is_javascript_file(Path::new("test.mjs")));
        assert!(is_javascript_file(Path::new("test.jsx")));
        assert!(!is_javascript_file(Path::new("test.txt")));
    }
}
