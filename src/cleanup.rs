//! LOGIC DỌN DẸP CLIP (thuần Rust, không dính GPUI): phát hiện thư mục lồng nhau, chuẩn bị một
//! lần quét, và đối chiếu từng đợt file với tập clip đã dùng trên các timeline.
//!
//! Backend chỉ cần liệt kê file media của một thư mục (`Backend::list_media`). Việc quyết định
//! "đã dùng hay chưa" nằm ở đây để quy tắc được giữ nguyên khi nối backend thật.

use std::collections::{HashSet, VecDeque};

use crate::backend::Backend;
use crate::paths;
use crate::state::{AppState, FolderId, ScanFolder, ScanProgress, UnusedClip, UsedSet};

/// Số file đối chiếu mỗi nhịp (MOCK): đủ nhỏ để thanh tiến trình chạy mượt khi có hàng trăm file.
pub const SCAN_CHUNK: usize = 25;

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
