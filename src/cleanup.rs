//! LOGIC DỌN DẸP CLIP (thuần Rust, không dính GPUI): phát hiện thư mục lồng nhau, chuẩn bị một
//! lần quét, và đối chiếu file của từng thư mục với tập clip đã dùng trên các timeline.
//!
//! Backend chỉ liệt kê file của một thư mục (`Backend::list_media`). Việc quyết định
//! "đã dùng hay chưa" nằm ở đây.

use std::collections::{HashSet, VecDeque};
use std::path::Path;

use crate::backend::MoveOutcome;
use crate::paths;
use crate::state::{
    AppState, FolderId, LogLine, MediaFile, MoveItem, MoveJob, MoveProgress, ScanFolder,
    ScanProgress, ScanRun, Tone, UnusedClip, UsedSet,
};

/// Tên thư mục chờ xóa, nằm ngay trong thư mục rà soát gốc. Ứng dụng KHÔNG xóa file, chỉ chuyển vào đây.
pub const HOLDING_DIR: &str = "_ChuaSuDung";

/// Tỷ lệ video/audio/ảnh "chưa dùng" vượt mức này thì cảnh báo người dùng kiểm tra đã nạp đủ
/// XML chưa.
pub const UNUSED_WARN_RATIO: f64 = 0.5;

/// Các cặp (cha, con) trong danh sách: thư mục cha chứa thư mục con.
pub fn nested_pairs(folders: &[ScanFolder]) -> Vec<(FolderId, FolderId)> {
    let mut pairs = Vec::new();
    for parent in folders {
        for child in folders {
            if paths::is_ancestor(&parent.path, &child.path) {
                pairs.push((parent.id, child.id));
            }
        }
    }
    pairs
}

/// Các thư mục tham gia ít nhất một cặp lồng nhau (giao diện đánh dấu cảnh báo cho chúng).
pub fn nested_ids(folders: &[ScanFolder]) -> HashSet<FolderId> {
    nested_pairs(folders)
        .into_iter()
        .flat_map(|(parent, child)| [parent, child])
        .collect()
}

/// Lý do chưa thể quét (nếu có).
pub fn blocker(state: &AppState) -> Option<&'static str> {
    // Quét khi còn file đang đọc thì clip của file đó sẽ bị coi nhầm là chưa dùng.
    if state.is_reading() {
        return Some("Đang đọc timeline, vui lòng đợi");
    }
    if state.summary().valid == 0 {
        return Some("Chưa có timeline hợp lệ để đối chiếu");
    }
    if state.folders.is_empty() {
        return Some("Chưa chọn thư mục nào để rà soát");
    }
    None
}

/// Tập mọi file mà các timeline đã nạp sử dụng: clip trên track video, mọi file khác được khai
/// báo trong XML (audio, timeline lồng...), và chính các file timeline (không bao giờ bị chuyển).
pub fn used_set(state: &AppState) -> UsedSet {
    let mut used = UsedSet::default();
    for timeline in &state.timelines {
        used.insert(&timeline.path);
        for clip in &timeline.clips {
            used.insert(&clip.source);
        }
        for file in &timeline.referenced {
            used.insert(file);
        }
    }
    used
}

/// Chuẩn bị một lần quét: xếp các thư mục vào hàng đợi liệt kê.
///
/// Khi các thư mục lồng nhau, thư mục ngoài cùng được liệt kê trước nên "sở hữu" file, và mỗi
/// file chỉ được tính một lần. Giao diện vẫn cảnh báo người dùng về việc lồng nhau.
pub fn prepare(state: &AppState, id: u64) -> Result<ScanProgress, &'static str> {
    if let Some(reason) = blocker(state) {
        return Err(reason);
    }

    let mut order: Vec<&ScanFolder> = state.folders.iter().collect();
    order.sort_by_key(|folder| paths::normalize(&folder.path).len());

    Ok(ScanProgress {
        id,
        pending: order
            .iter()
            .map(|folder| (folder.id, folder.path.clone()))
            .collect(),
        folders: order.len(),
        total: 0,
        done: 0,
        used_count: 0,
        media_total: 0,
        unused: Vec::new(),
        folder_files: Vec::new(),
        seen: HashSet::new(),
        used_set: Box::new(used_set(state)),
    })
}

/// Đối chiếu các file của một thư mục vừa liệt kê xong.
pub fn collect(progress: &mut ScanProgress, folder: FolderId, files: Vec<MediaFile>) {
    let mut count = 0usize;
    for mut file in files {
        if !progress.seen.insert(paths::normalize(&file.path)) {
            continue;
        }
        count += 1;
        progress.media_total += usize::from(file.media);
        if progress.used_set.contains(&file.path) {
            progress.used_count += 1;
        } else {
            // File đi kèm mà timeline đang dùng (hoặc là một timeline đã nạp) thì ở lại.
            let used = &progress.used_set;
            file.sidecars
                .retain(|sidecar| !used.contains(&file.path.with_file_name(&sidecar.name)));
            progress.unused.push(UnusedClip::from_file(folder, file));
        }
    }
    progress.total += count;
    progress.done += count;
    progress.folder_files.push((folder, count));
}

/// Lý do chưa thể di chuyển (nếu có).
pub fn move_blocker(state: &AppState) -> Option<&'static str> {
    if state.move_run.is_running() {
        return Some("Đang di chuyển file");
    }
    match &state.scan {
        ScanRun::Finished(report) if report.cancelled => Some("Lần quét đã bị hủy, hãy quét lại"),
        ScanRun::Finished(_) if state.review.selected_count() == 0 => {
            Some("Chưa chọn clip nào để di chuyển")
        }
        ScanRun::Finished(_) => None,
        _ => Some("Hãy quét thư mục trước"),
    }
}

/// Dựng danh sách việc di chuyển từ các clip đang chọn.
///
/// Mỗi clip (cùng các file đi kèm) đi vào `<thư mục rà soát>/_ChuaSuDung/<đường dẫn con ban đầu>`,
/// nên cấu trúc thư mục con được giữ nguyên.
pub fn prepare_move(state: &AppState) -> Result<MoveProgress, &'static str> {
    if let Some(reason) = move_blocker(state) {
        return Err(reason);
    }
    let ScanRun::Finished(report) = &state.scan else {
        return Err("Hãy quét thư mục trước");
    };

    let mut jobs = VecDeque::new();
    for (index, clip) in report.unused.iter().enumerate() {
        if !state.review.is_selected(index) {
            continue;
        }
        let Some(folder) = state.folders.iter().find(|folder| folder.id == clip.folder) else {
            continue;
        };

        let holding = folder.path.join(HOLDING_DIR);
        let relative_dir = clip
            .path
            .parent()
            .and_then(|dir| dir.strip_prefix(&folder.path).ok())
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let target_dir = holding.join(relative_dir);

        let mut items = vec![MoveItem {
            from: clip.path.clone(),
            to: target_dir.join(&clip.name),
        }];
        for sidecar in &clip.sidecars {
            items.push(MoveItem {
                from: clip.path.with_file_name(&sidecar.name),
                to: target_dir.join(&sidecar.name),
            });
        }

        jobs.push_back(MoveJob {
            index,
            name: clip.name.clone(),
            items,
            size_mb: clip.total_mb(),
            holding,
        });
    }

    if jobs.is_empty() {
        return Err("Chưa chọn clip nào để di chuyển");
    }
    Ok(MoveProgress::new(jobs))
}

/// Ghi nhận kết quả chuyển một clip.
pub fn apply_move(progress: &mut MoveProgress, job: &MoveJob, outcome: MoveOutcome) {
    match outcome {
        MoveOutcome::Moved => progress.note_moved(job),
        MoveOutcome::Failed(reason) => {
            progress.failed += 1;
            progress.log.push(LogLine::new(
                Tone::Danger,
                format!("Không chuyển được {}: {reason}", job.name),
            ));
        }
    }
    progress.done += 1;
}
