//! Cầu nối giữa bộ đọc FCP7 XML (bản egui) và dữ kiện mà giao diện GPUI cần (`ClipFacts`).
//!
//! Ở đây chỉ đọc và chuyển đổi dữ liệu. Cộng khoảng an toàn, gộp đoạn và bộ lọc là việc của
//! `plan.rs`, nên XML được đọc với padding bằng 0.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::pathurl::pathurl_to_filesystem_path;
use super::xml_parser::{self, ParseOutcome};
use crate::backend::TimelineInspection;
use crate::paths;
use crate::state::{ClipFacts, LogLine, Tone};

const BYTES_PER_MB: f64 = 1024.0 * 1024.0;

/// Đọc và kiểm tra một file timeline. Chạy ở luồng nền.
pub fn inspect(path: &Path) -> TimelineInspection {
    if path.is_dir() {
        return invalid("Đây là thư mục, hãy thả file timeline");
    }
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "xml" | "fcpxml" => {}
        "drp" => return invalid("Chưa đọc được .drp"),
        "" => return invalid("File không có phần mở rộng"),
        other => return invalid(format!("Định dạng .{other} không được hỗ trợ")),
    }

    match xml_parser::parse_timeline(path, 0.0, 0.0) {
        Ok(outcome) => to_inspection(path, outcome),
        Err(message) => invalid(short_reason(&message)),
    }
}

fn invalid(reason: impl Into<String>) -> TimelineInspection {
    TimelineInspection::Invalid {
        reason: reason.into(),
    }
}

/// Cột nguồn chỉ đủ chỗ cho một dòng ngắn, nên rút gọn thông báo lỗi của bộ đọc XML.
fn short_reason(message: &str) -> &'static str {
    if message.contains("FCPXML") {
        "Cần xuất dạng FCP7 XML"
    } else if message.starts_with("Không thể đọc file") {
        "Không đọc được file"
    } else if message.starts_with("Lỗi phân tích cú pháp") {
        "File XML bị lỗi cú pháp"
    } else if message.contains("track video") {
        "Timeline không có track video"
    } else {
        "Không phải timeline FCP7 XML"
    }
}

fn to_inspection(path: &Path, outcome: ParseOutcome) -> TimelineInspection {
    // Mọi file được khai báo trong XML (kể cả audio, timeline lồng) được coi là đã dùng.
    let mut referenced = Vec::new();
    let mut has_media = false;
    for file in &outcome.referenced_files {
        if let Some(source) = file.pathurl.as_deref().and_then(pathurl_to_filesystem_path) {
            has_media = true;
            referenced.push(source);
        }
        if let Some(name) = &file.name {
            referenced.push(PathBuf::from(name));
        }
    }

    // Gom các đoạn theo file gốc: mỗi file media một `ClipFacts`, giữ thứ tự xuất hiện.
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut clips: Vec<ClipFacts> = Vec::new();
    for interval in outcome.clips {
        let source = interval
            .source_path
            .as_deref()
            .and_then(pathurl_to_filesystem_path)
            .unwrap_or_else(|| PathBuf::from(&interval.file_name));
        let position = *index.entry(paths::normalize(&source)).or_insert_with(|| {
            clips.push(new_clip(source, &interval.file_name));
            clips.len() - 1
        });
        let clip = &mut clips[position];
        if clip.total_secs <= 0.0 {
            clip.total_secs = interval.file_duration_seconds.unwrap_or(0.0);
        }
        clip.segments.push((interval.start, interval.end));
    }
    for clip in &mut clips {
        clip.segments.sort_by(|a, b| a.0.total_cmp(&b.0));
    }

    if clips.is_empty() && !has_media {
        return invalid("Timeline không có clip nào");
    }

    TimelineInspection::Valid {
        clips,
        referenced,
        notes: notes(
            path,
            &outcome.warnings,
            &outcome.time_remap_files,
            &outcome.rate_mismatch_files,
        ),
    }
}

fn new_clip(source: PathBuf, xml_name: &str) -> ClipFacts {
    // Đường dẫn không tuyệt đối thì không tra đĩa (tránh khớp nhầm file trong thư mục đang chạy).
    let metadata = source
        .is_absolute()
        .then(|| std::fs::metadata(&source).ok())
        .flatten()
        .filter(|meta| meta.is_file());
    // Tên file thật (lấy từ đường dẫn) để LosslessCut mở đúng video.
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| xml_name.to_string());

    ClipFacts {
        name,
        source_found: metadata.is_some(),
        size_mb: metadata.map_or(0.0, |meta| meta.len() as f64 / BYTES_PER_MB),
        total_secs: 0.0,
        segments: Vec::new(),
        source,
    }
}

/// Ghi chú của bộ đọc XML, hiện trong nhật ký khi chuyển đổi.
fn notes(
    path: &Path,
    warnings: &[String],
    time_remap: &[String],
    rate_mismatch: &[String],
) -> Vec<LogLine> {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut notes: Vec<LogLine> = warnings
        .iter()
        .map(|warning| LogLine::new(Tone::Warning, format!("{file}: {warning}")))
        .collect();
    if !time_remap.is_empty() {
        notes.push(LogLine::new(
            Tone::Info,
            format!(
                "{file}: đã tính lại điểm cắt cho {} file dùng Time Remap: {}",
                time_remap.len(),
                time_remap.join(", ")
            ),
        ));
    }
    if !rate_mismatch.is_empty() {
        notes.push(LogLine::new(
            Tone::Info,
            format!(
                "{file}: {} file khác FPS dự án, đã quy đổi theo timeline: {}",
                rate_mismatch.len(),
                rate_mismatch.join(", ")
            ),
        ));
    }
    notes
}
