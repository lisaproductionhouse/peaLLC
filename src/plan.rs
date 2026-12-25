//! KẾ HOẠCH XUẤT .llc: từ dữ kiện của từng clip và cấu hình, quyết định xuất hay bỏ qua.
//!
//! Rust thuần, không dính GPUI. Dữ kiện (`ClipFacts`) do backend cung cấp khi đọc timeline;
//! phần cộng khoảng an toàn, gộp đoạn và đánh giá bộ lọc ở đây là quy tắc của ứng dụng.
//! `Controller` tính lại kế hoạch mỗi khi timeline hoặc cấu hình đổi, nên phần "Xem trước"
//! phản hồi ngay.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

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
            Some(&position) => {
                let known = &mut merged[position];
                // Timeline nạp sau có thể biết thêm điều timeline trước chưa biết
                // (thời lượng file, hoặc ổ đĩa đã được cắm lại).
                if known.total_secs <= 0.0 {
                    known.total_secs = clip.total_secs;
                }
                if !known.source_found && clip.source_found {
                    known.source_found = true;
                    known.size_mb = clip.size_mb;
                }
                known.segments.extend(clip.segments.iter().copied());
            }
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
/// `total == 0` nghĩa là chưa biết thời lượng file: khi đó không kẹp đầu cuối.
fn merge_segments(
    segments: &[(f64, f64)],
    extend_in: f64,
    extend_out: f64,
    total: f64,
) -> Vec<(f64, f64)> {
    let mut extended: Vec<(f64, f64)> = segments
        .iter()
        .map(|&(start, end)| {
            let padded = end + extend_out;
            // Khi kẹp theo thời lượng cũng không cắt ngắn hơn điểm ra mà timeline đang dùng.
            let upper = if total > 0.0 {
                padded.min(total.max(end))
            } else {
                padded
            };
            ((start - extend_in).max(0.0), upper)
        })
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
    // Chuyển đổi khi còn timeline đang đọc sẽ thiếu đoạn cắt của timeline đó.
    if state.is_reading() {
        return Some("Đang đọc timeline, vui lòng đợi");
    }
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

    // Cảnh báo và ghi chú khi đọc XML đứng đầu nhật ký.
    for line in state.timelines.iter().flat_map(|timeline| timeline.notes.iter()) {
        if matches!(line.tone, Tone::Warning | Tone::Danger) {
            prepared.warnings += 1;
        }
        push_log(&mut prepared.log, line.tone, line.text.clone());
    }

    // Theo từng việc: thư mục gốc của clip ghi vào thư mục chung (để tách clip trùng tên).
    let mut source_dirs: Vec<Option<PathBuf>> = Vec::new();

    for item in &set.items {
        match item.plan.decision {
            Decision::Export => {
                let (dir, shared) = match &item.plan.target {
                    Target::NextToSource(dir) => (dir, false),
                    Target::Fallback(dir) => (dir, true),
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

                source_dirs.push(
                    item.clip
                        .source
                        .parent()
                        .filter(|_| shared)
                        .map(Path::to_path_buf),
                );
                prepared.jobs.push(ExportJob {
                    clip_name: item.clip.name.clone(),
                    output: dir.join(llc_file_name(&item.clip.name)),
                    subfolder: None,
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

    separate_same_names(&mut prepared.jobs, &source_dirs, &mut prepared.log);

    // Chỉ còn trùng khi không tách được (ví dụ hai clip cùng tên gốc trong một thư mục).
    let mut outputs: HashSet<String> = HashSet::new();
    for job in &prepared.jobs {
        if !outputs.insert(paths::normalize(&job.output)) {
            let file = llc_file_name(&job.clip_name);
            push_log(
                &mut prepared.log,
                Tone::Warning,
                format!("Nhiều clip cùng ghi vào {file}: bản ghi sau sẽ đè bản trước"),
            );
        }
    }

    Ok(prepared)
}

/// Nhiều clip trùng tên cùng ghi vào một thư mục chung sẽ đè lên nhau: mỗi clip được tách vào
/// một thư mục con đặt theo thư mục gốc của nó, tên file `.llc` giữ nguyên. File lưu cạnh video
/// gốc thì không bao giờ bị dời đi.
fn separate_same_names(
    jobs: &mut [ExportJob],
    source_dirs: &[Option<PathBuf>],
    log: &mut Vec<LogLine>,
) {
    // Nhóm theo file .llc sẽ ghi (không phân biệt hoa thường), giữ thứ tự xuất hiện.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_of: HashMap<String, usize> = HashMap::new();
    for (index, job) in jobs.iter().enumerate() {
        let group = *group_of
            .entry(paths::normalize(&job.output))
            .or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
        groups[group].push(index);
    }

    for group in groups.iter().filter(|group| group.len() > 1) {
        let (members, dirs): (Vec<usize>, Vec<&Path>) = group
            .iter()
            .filter_map(|&index| source_dirs[index].as_deref().map(|dir| (index, dir)))
            .unzip();
        let Some(labels) = folder_labels(&dirs) else {
            continue;
        };

        let file = llc_file_name(&jobs[group[0]].clip_name);
        let mut used: Vec<&str> = Vec::new();
        for (&index, label) in members.iter().zip(&labels) {
            if label.is_empty() {
                continue;
            }
            let job = &mut jobs[index];
            if let (Some(dir), Some(name)) = (job.output.parent(), job.output.file_name()) {
                job.output = dir.join(label).join(name);
                job.subfolder = Some(label.clone());
                if !used.contains(&label.as_str()) {
                    used.push(label);
                }
            }
        }
        if !used.is_empty() {
            push_log(
                log,
                Tone::Info,
                format!("Trùng tên {file}: lưu vào thư mục con {}", used.join(", ")),
            );
        }
    }
}

/// Tên thư mục con cho từng thư mục gốc: ít cấp nhất đủ để phân biệt chúng, bỏ những cấp mà mọi
/// thư mục đều giống nhau (thẻ máy quay cho ra `Card1`, `Card2` thay vì cùng là `CLIP`). Tên rỗng
/// nghĩa là giữ ở thư mục chung. `None` nếu không tách được: mọi clip nằm chung một thư mục, hoặc
/// không có tên thư mục nào để đặt.
fn folder_labels(dirs: &[&Path]) -> Option<Vec<String>> {
    // Tên các cấp của mỗi thư mục, cấp gần file nhất đứng trước.
    let chains: Vec<Vec<String>> = dirs
        .iter()
        .map(|dir| {
            dir.components()
                .rev()
                .filter_map(|component| match component {
                    Component::Normal(name) => Some(name),
                    Component::Prefix(prefix) => Some(prefix.as_os_str()),
                    _ => None,
                })
                .map(|name| folder_name(&name.to_string_lossy()))
                .filter(|name| !name.is_empty())
                .collect()
        })
        .collect();
    let keys: Vec<String> = dirs.iter().map(|dir| paths::normalize(dir)).collect();
    if keys.len() > 1 && keys.iter().all(|key| *key == keys[0]) {
        return None;
    }

    let deepest = chains.iter().map(Vec::len).max().unwrap_or(0);
    (1..=deepest).find_map(|depth| {
        let lower = |chain: &[String], level: usize| chain.get(level).map(|name| name.to_lowercase());
        let differs: Vec<bool> = (0..depth)
            .map(|level| {
                chains.len() == 1
                    || chains
                        .iter()
                        .any(|chain| lower(chain, level) != lower(&chains[0], level))
            })
            .collect();
        let labels: Vec<String> = chains
            .iter()
            .map(|chain| {
                (0..depth)
                    .rev()
                    .filter(|&level| differs[level])
                    .filter_map(|level| chain.get(level).map(String::as_str))
                    .collect::<Vec<_>>()
                    .join("_")
            })
            .collect();
        // Hai thư mục khác nhau phải có hai tên khác nhau (trên Windows/macOS không phân biệt
        // hoa thường).
        let distinct = (0..labels.len()).all(|a| {
            (0..a).all(|b| keys[a] == keys[b] || labels[a].to_lowercase() != labels[b].to_lowercase())
        });
        distinct.then_some(labels)
    })
}

/// Bỏ ký tự không dùng được trong tên thư mục (ví dụ dấu `:` của ổ đĩa `D:`).
fn folder_name(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .collect::<String>()
        .trim_end_matches(&['.', ' '][..])
        .to_string()
}

fn push_log(log: &mut Vec<LogLine>, tone: Tone, text: String) {
    if log.len() < MAX_PREPARED_LOG {
        log.push(LogLine::new(tone, text));
    }
}

/// Tên file `.llc` của một clip: `<tên file gốc bỏ đuôi>-proj.llc`.
/// Đây là quy ước đặt tên để LosslessCut tự nhận khi mở video.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llc_name_drops_only_the_last_extension() {
        assert_eq!(llc_file_name("C7646.MP4"), "C7646-proj.llc");
        assert_eq!(llc_file_name("clip.mov"), "clip-proj.llc");
        assert_eq!(llc_file_name("video.final.mov"), "video.final-proj.llc");
    }

    fn labels(dirs: &[&str]) -> Option<Vec<String>> {
        let dirs: Vec<&Path> = dirs.iter().map(Path::new).collect();
        folder_labels(&dirs)
    }

    #[test]
    fn subfolders_use_the_fewest_levels_that_tell_sources_apart() {
        assert_eq!(labels(&["/a/Day1", "/a/Day2"]).unwrap(), ["Day1", "Day2"]);
        assert_eq!(
            labels(&["/x/Card1/PRIVATE/CLIP", "/x/Card2/PRIVATE/CLIP"]).unwrap(),
            ["Card1", "Card2"]
        );
        assert_eq!(
            labels(&["/r/A/Day1", "/r/A/Day2", "/r/B/Day1"]).unwrap(),
            ["A_Day1", "A_Day2", "B_Day1"]
        );
        assert_eq!(labels(&["/a/Day1"]).unwrap(), ["Day1"]);
    }

    #[test]
    fn clips_from_one_folder_cannot_be_separated() {
        assert_eq!(labels(&["/a/Day1", "/a/Day1"]), None);
        assert_eq!(labels(&[""]), None);
    }

    #[test]
    fn overlapping_and_touching_segments_are_merged() {
        let merged = merge_segments(&[(10.0, 12.0), (1.0, 5.0), (5.0, 8.0)], 0.0, 0.0, 0.0);
        assert_eq!(merged, vec![(1.0, 8.0), (10.0, 12.0)]);
    }

    #[test]
    fn padding_stays_inside_the_file_when_duration_is_known() {
        let merged = merge_segments(&[(1.0, 9.0)], 2.0, 2.0, 10.0);
        assert_eq!(merged, vec![(0.0, 10.0)]);
    }

    #[test]
    fn padding_is_not_clamped_when_duration_is_unknown() {
        let merged = merge_segments(&[(4.0, 6.0)], 1.0, 1.0, 0.0);
        assert_eq!(merged, vec![(3.0, 7.0)]);
    }

    #[test]
    fn a_segment_is_never_shortened_by_a_too_small_duration() {
        let merged = merge_segments(&[(4.0, 12.0)], 0.0, 1.0, 10.0);
        assert_eq!(merged, vec![(4.0, 12.0)]);
    }
}
