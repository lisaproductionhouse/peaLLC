//! KẾ HOẠCH XUẤT .llc: từ dữ kiện của từng clip và cấu hình, quyết định xuất hay bỏ qua.
//!
//! Rust thuần, không dính GPUI. Dữ kiện (`ClipFacts`) do backend cung cấp (hiện là MOCK);
//! phần cộng khoảng an toàn, gộp đoạn và đánh giá bộ lọc ở đây là quy tắc của ứng dụng,
//! nên có thể giữ nguyên khi nối backend thật. Giao diện gọi `build` ở mỗi lần vẽ nên phần
//! "Xem trước" phản hồi ngay khi người dùng đổi cấu hình.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::paths;
use crate::state::{
    AppState, ClipFacts, ConvertSettings, ExportJob, FilterKind, LogLine, PreviewFilter, Tone,
};

/// Số dòng nhật ký tối đa tạo ra trước khi chạy (cảnh báo biết trước).
const MAX_PREPARED_LOG: usize = 200;

/// Lý do một clip không được xuất.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    SmallFile,
    MostlyUsed,
    TooManySegments,
    MissingSource,
    NoOutputDir,
}

impl SkipReason {
    /// Nhãn ngắn hiện ở cột "Kết quả" của danh sách xem trước.
    pub fn label(self) -> &'static str {
        match self {
            SkipReason::SmallFile => "File quá nhỏ",
            SkipReason::MostlyUsed => "Đã dùng nhiều",
            SkipReason::TooManySegments => "Quá nhiều đoạn",
            SkipReason::MissingSource => "Thiếu file gốc",
            SkipReason::NoOutputDir => "Chưa có nơi lưu",
        }
    }

    /// Bị bỏ qua do một bộ lọc (khác với việc không có chỗ để lưu).
    pub fn is_filter(self) -> bool {
        !matches!(self, SkipReason::NoOutputDir)
    }

    /// Đáng chú ý hơn một lần bỏ qua bình thường: hiện bằng màu cảnh báo.
    pub fn is_warning(self) -> bool {
        matches!(self, SkipReason::MissingSource | SkipReason::NoOutputDir)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Export,
    Skip(SkipReason),
}

/// Thư mục sẽ chứa file `.llc` của một clip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    NextToSource(PathBuf),
    Fallback(PathBuf),
    Unavailable,
}

/// Kết quả lên kế hoạch cho một clip.
#[derive(Clone, Debug)]
pub struct ClipPlan {
    /// Các đoạn cắt sau khi cộng khoảng an toàn và gộp những đoạn chồng nhau (giây).
    pub merged: Vec<(f64, f64)>,
    /// Phần trăm thời lượng gốc nằm trong các đoạn cắt.
    pub used_pct: f64,
    pub decision: Decision,
    pub target: Target,
}

pub struct PlanItem {
    pub clip: ClipFacts,
    pub plan: ClipPlan,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PlanSummary {
    pub total: usize,
    pub export: usize,
    pub skipped: usize,
}

#[derive(Default)]
pub struct PlanSet {
    pub items: Vec<PlanItem>,
    pub summary: PlanSummary,
}

/// Gộp dữ liệu từ mọi timeline: cùng một file media xuất hiện ở nhiều timeline chỉ còn một clip,
/// với các đoạn được dùng của tất cả timeline hợp lại ("gộp dữ liệu thông minh").
pub fn merged_clips(state: &AppState) -> Vec<ClipFacts> {
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut merged: Vec<ClipFacts> = Vec::new();

    for clip in state
        .timelines
        .iter()
        .flat_map(|timeline| timeline.clips.iter())
    {
        let key = paths::normalize(&clip.source);
        match index.get(&key) {
            Some(&position) => merged[position]
                .segments
                .extend(clip.segments.iter().copied()),
            None => {
                index.insert(key, merged.len());
                merged.push(clip.clone());
            }
        }
    }

    for clip in &mut merged {
        clip.segments.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    merged
}

/// Lên kế hoạch cho mọi clip (đã gộp) của mọi timeline hợp lệ đã nạp.
pub fn build(state: &AppState) -> PlanSet {
    let items: Vec<PlanItem> = merged_clips(state)
        .into_iter()
        .map(|clip| {
            let plan = plan_clip(&clip, &state.convert);
            PlanItem { clip, plan }
        })
        .collect();

    let export = items
        .iter()
        .filter(|item| item.plan.decision == Decision::Export)
        .count();
    let summary = PlanSummary {
        total: items.len(),
        export,
        skipped: items.len() - export,
    };

    PlanSet { items, summary }
}

pub fn plan_clip(clip: &ClipFacts, settings: &ConvertSettings) -> ClipPlan {
    let merged = merge_segments(
        &clip.segments,
        settings.extend_in,
        settings.extend_out,
        clip.total_secs,
    );
    let used_secs: f64 = merged.iter().map(|(start, end)| end - start).sum();
    let used_pct = if clip.total_secs > 0.0 {
        used_secs / clip.total_secs * 100.0
    } else {
        0.0
    };

    let target = if settings.save_next_to_source && clip.source_found {
        match clip.source.parent() {
            Some(dir) => Target::NextToSource(dir.to_path_buf()),
            None => fallback_target(settings),
        }
    } else {
        fallback_target(settings)
    };

    let decision = decide(clip, settings, merged.len(), used_pct, &target);

    ClipPlan {
        merged,
        used_pct,
        decision,
        target,
    }
}

fn fallback_target(settings: &ConvertSettings) -> Target {
    match &settings.fallback_dir {
        Some(dir) => Target::Fallback(dir.clone()),
        None => Target::Unavailable,
    }
}

/// Kiểm tra lần lượt từng bộ lọc đang bật; bộ lọc đầu tiên không thỏa sẽ quyết định lý do.
fn decide(
    clip: &ClipFacts,
    settings: &ConvertSettings,
    segment_count: usize,
    used_pct: f64,
    target: &Target,
) -> Decision {
    let min_size = settings.filter(FilterKind::MinSize);
    if min_size.enabled && !(clip.size_mb > min_size.value) {
        return Decision::Skip(SkipReason::SmallFile);
    }

    let max_used = settings.filter(FilterKind::MaxUsedRatio);
    if max_used.enabled && used_pct > max_used.value {
        return Decision::Skip(SkipReason::MostlyUsed);
    }

    let max_segments = settings.filter(FilterKind::MaxSegments);
    if max_segments.enabled && !((segment_count as f64) < max_segments.value) {
        return Decision::Skip(SkipReason::TooManySegments);
    }

    if settings.filter(FilterKind::SourceExists).enabled && !clip.source_found {
        return Decision::Skip(SkipReason::MissingSource);
    }

    if matches!(target, Target::Unavailable) {
        return Decision::Skip(SkipReason::NoOutputDir);
    }

    Decision::Export
}

/// Cộng khoảng an toàn vào hai đầu mỗi đoạn (kẹp trong `0..=total`) rồi gộp những đoạn chồng nhau.
fn merge_segments(
    segments: &[(f64, f64)],
    extend_in: f64,
    extend_out: f64,
    total: f64,
) -> Vec<(f64, f64)> {
    let mut extended: Vec<(f64, f64)> = segments
        .iter()
        .map(|&(start, end)| ((start - extend_in).max(0.0), (end + extend_out).min(total)))
        .collect();
    extended.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut merged: Vec<(f64, f64)> = Vec::with_capacity(extended.len());
    for (start, end) in extended {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
}

/// Lý do không cho bấm "Chuyển đổi" (nếu có).
pub fn blocker(state: &AppState, summary: &PlanSummary) -> Option<&'static str> {
    if state.summary().valid == 0 {
        return Some("Chưa có timeline hợp lệ để chuyển đổi");
    }
    if state.convert.needs_output_dir() {
        return Some("Chưa chọn thư mục xuất");
    }
    if summary.export == 0 {
        return Some("Không có clip nào được xuất, hãy kiểm tra các bộ lọc");
    }
    None
}

/// Kết quả chuẩn bị cho một lần chuyển đổi.
pub struct Prepared {
    pub jobs: Vec<ExportJob>,
    /// Clip bị bỏ qua do bộ lọc.
    pub skipped: usize,
    pub warnings: usize,
    pub log: Vec<LogLine>,
}

/// Dựng danh sách việc cần làm từ kế hoạch hiện tại, hoặc trả về lý do không thể bắt đầu.
pub fn prepare(state: &AppState) -> Result<Prepared, &'static str> {
    let set = build(state);
    if let Some(reason) = blocker(state, &set.summary) {
        return Err(reason);
    }

    let settings = &state.convert;
    let mut prepared = Prepared {
        jobs: Vec::new(),
        skipped: 0,
        warnings: 0,
        log: Vec::new(),
    };

    for item in &set.items {
        match item.plan.decision {
            Decision::Export => {
                let dir = match &item.plan.target {
                    Target::NextToSource(dir) | Target::Fallback(dir) => dir,
                    Target::Unavailable => continue,
                };

                let used_fallback_for_missing =
                    settings.save_next_to_source && !item.clip.source_found;
                if used_fallback_for_missing {
                    prepared.warnings += 1;
                    push_log(
                        &mut prepared.log,
                        Tone::Warning,
                        format!(
                            "Không tìm thấy file gốc của {}: lưu vào thư mục dự phòng",
                            item.clip.name
                        ),
                    );
                }

                prepared.jobs.push(ExportJob {
                    clip_name: item.clip.name.clone(),
                    output: dir.join(llc_file_name(&item.clip.name)),
                    segments: item.plan.merged.clone(),
                });
            }
            Decision::Skip(reason) if reason.is_filter() => prepared.skipped += 1,
            Decision::Skip(_) => {
                prepared.warnings += 1;
                push_log(
                    &mut prepared.log,
                    Tone::Warning,
                    format!("Bỏ qua {}: chưa có nơi lưu file .llc", item.clip.name),
                );
            }
        }
    }

    Ok(prepared)
}

fn push_log(log: &mut Vec<LogLine>, tone: Tone, text: String) {
    if log.len() < MAX_PREPARED_LOG {
        log.push(LogLine::new(tone, text));
    }
}

/// Tên file `.llc` của một clip: `<tên file gốc bỏ đuôi>-proj.llc`.
/// BACKEND: đây là quy ước đặt tên để LosslessCut tự nhận khi mở video; hãy kiểm tra lại
/// với phiên bản LosslessCut bạn dùng khi nối backend thật.
pub fn llc_file_name(clip_name: &str) -> String {
    let stem = Path::new(clip_name)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| clip_name.to_string());
    format!("{stem}-proj.llc")
}

/// Dung lượng dễ đọc: "850 MB", "1.4 GB".
pub fn format_size(megabytes: f64) -> String {
    if megabytes >= 1024.0 {
        format!("{:.1} GB", megabytes / 1024.0)
    } else {
        format!("{megabytes:.0} MB")
    }
}

/// Chỉ số các clip thuộc nhóm `filter` của góc nhìn Xem trước.
pub fn visible_indices(plans: &PlanSet, filter: PreviewFilter) -> Vec<usize> {
    plans
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| match filter {
            PreviewFilter::All => true,
            PreviewFilter::Export => item.plan.decision == Decision::Export,
            PreviewFilter::Skipped => item.plan.decision != Decision::Export,
        })
        .map(|(index, _)| index)
        .collect()
}
