//! Giải mã `<pathurl>` trong XML thành đường dẫn hệ thống (chuyển từ `filters.rs` bản egui).

use std::path::PathBuf;

/// Giải mã percent-encoding (ví dụ "%20" -> khoảng trắng) trong một chuỗi.
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                out.push(((hi * 16) + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Giải mã `pathurl` dạng `file://...` (đã percent-encode, ghi trong XML) thành đường dẫn hệ
/// thống file thực tế. Trả về `None` nếu không phải định dạng `file://`.
///
/// Xử lý cả 2 dạng đường dẫn:
/// - Windows: `file://localhost/G:/PROJECT/...` -> `G:/PROJECT/...`
/// - Unix: `file://localhost/Volumes/Drive/...` -> `/Volumes/Drive/...`
pub fn pathurl_to_filesystem_path(pathurl: &str) -> Option<PathBuf> {
    let without_scheme = pathurl.strip_prefix("file://")?;
    let path_part = match without_scheme.find('/') {
        Some(idx) => &without_scheme[idx..],
        None => without_scheme,
    };
    let decoded = percent_decode(path_part);

    // Dạng Windows: "/G:/PROJECT/..." -> bỏ dấu '/' đầu để thành "G:/PROJECT/...".
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        Some(PathBuf::from(&decoded[1..]))
    } else {
        Some(PathBuf::from(decoded))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_encoded_spaces() {
        assert_eq!(percent_decode("Doanh%20nhan%20tai%20sac"), "Doanh nhan tai sac");
    }

    #[test]
    fn converts_windows_style_pathurl_correctly() {
        let path = pathurl_to_filesystem_path("file://localhost/G:/PROJECT/CLIP/C7646.MP4").unwrap();
        assert_eq!(path, PathBuf::from("G:/PROJECT/CLIP/C7646.MP4"));
    }

    #[test]
    fn converts_unix_style_pathurl_correctly() {
        let path = pathurl_to_filesystem_path("file://localhost/Volumes/Drive/CLIP/C7646.MP4").unwrap();
        assert_eq!(path, PathBuf::from("/Volumes/Drive/CLIP/C7646.MP4"));
    }

    #[test]
    fn decodes_the_encoded_drive_colon() {
        let path = pathurl_to_filesystem_path("file://localhost/G%3a/CLIP/a%20b.MP4").unwrap();
        assert_eq!(path, PathBuf::from("G:/CLIP/a b.MP4"));
    }
}
