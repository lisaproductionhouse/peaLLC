//! Ghi file project `.llc` của LosslessCut (chuyển từ `llc_writer.rs` bản egui).
//! Tên file đầu ra do `plan::llc_file_name` quyết định.

use std::fs;
use std::path::Path;

/// Định dạng số giây: làm tròn 6 chữ số thập phân để loại nhiễu dấu phẩy
/// động phát sinh từ phép chia/cộng trừ, sau đó in ra dạng ngắn gọn nhất
/// (giống cách LosslessCut/JavaScript in số), luôn đảm bảo có dấu chấm
/// thập phân (ví dụ 2 -> "2.0") để nhất quán với định dạng số thực.
pub fn format_seconds(v: f64) -> String {
    let rounded = (v * 1_000_000.0).round() / 1_000_000.0;
    let mut s = format!("{}", rounded);
    if !s.contains('.') {
        s.push_str(".0");
    }
    s
}

/// Escape dấu nháy đơn / dấu gạch chéo ngược trong tên file, phòng trường
/// hợp hiếm gặp tên file chứa các ký tự này (JSON5 dùng nháy đơn cho chuỗi).
fn escape_single_quotes(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Sinh nội dung file `.llc` theo đúng cú pháp JSON5 mà LosslessCut sử dụng:
/// key không có dấu ngoặc kép, chuỗi dùng nháy đơn, thụt lề 2 dấu cách.
pub fn generate_llc_content(media_file_name: &str, segments: &[(f64, f64)]) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  version: 2,\n");
    out.push_str(&format!(
        "  mediaFileName: '{}',\n",
        escape_single_quotes(media_file_name)
    ));
    out.push_str("  cutSegments: [\n");
    for (start, end) in segments {
        out.push_str("    {\n");
        out.push_str(&format!("      start: {},\n", format_seconds(*start)));
        out.push_str(&format!("      end: {},\n", format_seconds(*end)));
        out.push_str("      name: '',\n");
        out.push_str("      selected: true,\n");
        out.push_str("    },\n");
    }
    out.push_str("  ],\n");
    out.push_str("}\n");
    out
}

/// Ghi file `.llc` tại `path`. Trả về `true` nếu đã ghi đè một file có sẵn.
///
/// Thư mục đích vừa bị xóa thì được tạo lại đúng MỘT cấp, không dựng cả cây thư mục: nếu ổ đĩa
/// đã rút thì phải báo lỗi chứ không được âm thầm tạo ra một cây thư mục giả ở chỗ khác.
pub fn write_llc_file(
    path: &Path,
    media_file_name: &str,
    segments: &[(f64, f64)],
) -> Result<bool, String> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() && !dir.is_dir() {
            fs::create_dir(dir)
                .map_err(|e| format!("không tạo được thư mục {}: {e}", dir.display()))?;
        }
    }
    let overwritten = path.exists();
    fs::write(path, generate_llc_content(media_file_name, segments)).map_err(|e| e.to_string())?;
    Ok(overwritten)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_clean_decimals_without_trailing_zeros() {
        assert_eq!(format_seconds(2.16), "2.16");
        assert_eq!(format_seconds(3.32), "3.32");
    }

    #[test]
    fn formats_whole_numbers_with_one_decimal() {
        assert_eq!(format_seconds(5.0), "5.0");
        assert_eq!(format_seconds(0.0), "0.0");
    }

    #[test]
    fn rounds_away_floating_point_noise() {
        let noisy = 54.0_f64 / 25.0_f64 - 0.0_f64 + 0.0_f64;
        assert_eq!(format_seconds(noisy), "2.16");
    }

    #[test]
    fn generated_content_matches_losslesscut_sample_exactly() {
        // Đối chiếu CHÍNH XÁC với C7646-proj.llc mẫu người dùng cung cấp.
        let content = generate_llc_content("C7646.MP4", &[(2.16, 3.32)]);
        let expected = "{\n  version: 2,\n  mediaFileName: 'C7646.MP4',\n  cutSegments: [\n    {\n      start: 2.16,\n      end: 3.32,\n      name: '',\n      selected: true,\n    },\n  ],\n}\n";
        assert_eq!(content, expected);
    }

    #[test]
    fn generates_multiple_cut_segments_for_multiple_intervals() {
        let content = generate_llc_content("a.mp4", &[(1.0, 2.0), (5.0, 6.0)]);
        assert_eq!(content.matches("start:").count(), 2);
        assert_eq!(content.matches("end:").count(), 2);
    }

    #[test]
    fn escapes_single_quotes_in_media_file_name() {
        let content = generate_llc_content("it's a clip.mp4", &[(0.0, 1.0)]);
        assert!(content.contains("mediaFileName: 'it\\'s a clip.mp4',"));
    }

    #[test]
    fn write_and_detect_overwrite() {
        let dir = std::env::temp_dir().join(format!("peallc_llc_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Sample-proj.llc");

        assert!(!write_llc_file(&path, "Sample.mp4", &[(1.0, 2.0)]).unwrap());
        assert!(write_llc_file(&path, "Sample.mp4", &[(1.0, 2.0)]).unwrap());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn does_not_build_a_missing_directory_tree() {
        let dir = std::env::temp_dir().join(format!("peallc_llc_tree_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("unplugged/drive/a-proj.llc");

        assert!(write_llc_file(&path, "a.mp4", &[(0.0, 1.0)]).is_err());
        assert!(!dir.exists());
    }
}
