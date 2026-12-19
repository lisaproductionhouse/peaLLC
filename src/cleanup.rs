//! LOGIC DỌN DẸP CLIP (thuần Rust, không dính GPUI): phát hiện thư mục lồng nhau, chuẩn bị một
//! lần quét, và đối chiếu từng đợt file với tập clip đã dùng trên các timeline.
//!
//! Backend chỉ cần liệt kê file media của một thư mục (`Backend::list_media`). Việc quyết định
//! "đã dùng hay chưa" nằm ở đây để quy tắc được giữ nguyên khi nối backend thật.

use std::collections::{HashSet, VecDeque};
use std::path::Path;

use crate::backend::{Backend, MoveOutcome};
use crate::paths;
use crate::state::{
    AppState, FolderId, LogLine, MoveItem, MoveJob, MoveProgress, ScanFolder, ScanProgress, ScanRun,
    Tone, UnusedClip, UsedSet,
};

/// Số file đối chiếu mỗi nhịp (MOCK): đủ nhỏ để thanh tiến trình chạy mượt khi có hàng trăm file.
pub const SCAN_CHUNK: usize = 25;

/// Tên thư mục chờ xóa, nằm ngay trong thư mục rà soát gốc. Ứng dụng KHÔNG xóa file, chỉ chuyển vào đây.
pub const HOLDING_DIR: &str = "_ChuaSuDung";

/// Số clip chuyển mỗi nhịp (MOCK).
pub const MOVE_CHUNK: usize = 12;

/// Tỷ lệ clip "chưa dùng" vượt mức này thì cảnh báo người dùng kiểm tra đã nạp đủ XML chưa.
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
    if state.summary().valid == 0 {
        return Some("Chưa có timeline hợp lệ để đối chiếu");
    }
    if state.folders.is_empty() {
        return Some("Chưa chọn thư mục nào để rà soát");
    }
    None
}

/// Tập mọi file media mà các timeline đã nạp sử dụng.
pub fn used_set(state: &AppState) -> UsedSet {
    let mut used = UsedSet::default();
    for clip in state
        .timelines
        .iter()
        .flat_map(|timeline| timeline.clips.iter())
    {
        used.insert(&clip.source);
    }
    used
}

/// Chuẩn bị một lần quét: liệt kê file của từng thư mục rồi xếp vào hàng đợi.
///
/// Khi các thư mục lồng nhau, thư mục ngoài cùng được "sở hữu" file trước và mỗi file chỉ được
/// quét một lần. Giao diện vẫn cảnh báo người dùng về việc lồng nhau.
pub fn prepare(state: &AppState, backend: &dyn Backend) -> Result<ScanProgress, &'static str> {
    if let Some(reason) = blocker(state) {
        return Err(reason);
    }

    let mut order: Vec<&ScanFolder> = state.folders.iter().collect();
    order.sort_by_key(|folder| paths::normalize(&folder.path).len());

    let mut seen: HashSet<String> = HashSet::new();
    let mut queue = VecDeque::new();
    let mut folder_files = Vec::new();

    for folder in order {
        let mut count = 0usize;
        // BACKEND: liệt kê file media của thư mục này, kèm file đi kèm (sidecar) của từng clip.
        // Bản thật cần bỏ qua thư mục `_ChuaSuDung` (file đã dọn từ trước) và nên chạy nền.
        for file in backend.list_media(&folder.path) {
            if seen.insert(paths::normalize(&file.path)) {
                queue.push_back((folder.id, file));
                count += 1;
            }
        }
        folder_files.push((folder.id, count));
    }

    Ok(ScanProgress {
        total: queue.len(),
        queue,
        done: 0,
        used_count: 0,
        unused: Vec::new(),
        folder_files,
        used_set: used_set(state),
    })
}

/// Đối chiếu tối đa `SCAN_CHUNK` file. Trả về `true` khi đã hết hàng đợi.
pub fn advance(progress: &mut ScanProgress) -> bool {
    for _ in 0..SCAN_CHUNK {
        let Some((folder, file)) = progress.queue.pop_front() else {
            break;
        };

        if progress.used_set.contains(&file.path) {
            progress.used_count += 1;
        } else {
            progress.unused.push(UnusedClip::from_file(folder, file));
        }
        progress.done += 1;
    }
    progress.queue.is_empty()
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

/// Chuyển tối đa `MOVE_CHUNK` clip. Trả về `true` khi đã hết hàng đợi.
pub fn advance_move(progress: &mut MoveProgress, backend: &dyn Backend) -> bool {
    for _ in 0..MOVE_CHUNK {
        let Some(job) = progress.queue.pop_front() else {
            break;
        };

        // BACKEND: chuyển clip và file đi kèm vào thư mục `_ChuaSuDung` (không xóa).
        match backend.move_to_holding(&job) {
            MoveOutcome::Moved => progress.note_moved(&job),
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
    progress.queue.is_empty()
}
