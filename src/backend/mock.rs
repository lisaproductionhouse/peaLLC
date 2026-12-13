//! MOCK: backend giả lập cho Chặng 1.
//!
//! Không đọc nội dung file; chỉ dựa vào tên và phần mở rộng để tạo kết quả ổn định
//! (cùng một tên file luôn ra cùng số clip). Xóa module này khi đã có backend thật.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Backend, TimelineInspection};

pub struct MockBackend;

impl MockBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Backend for MockBackend {
    fn is_mock(&self) -> bool {
        true
    }

    fn inspect_timeline(&self, path: &Path) -> TimelineInspection {
        if path.is_dir() {
            return TimelineInspection::Invalid {
                reason: "Đây là thư mục, hãy thả file timeline".to_string(),
            };
        }

        let extension = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        match extension.as_str() {
            "xml" | "fcpxml" | "drp" => {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                TimelineInspection::Valid {
                    clip_count: 12 + fnv1a(&name) % 160,
                }
            }
            "" => TimelineInspection::Invalid {
                reason: "File không có phần mở rộng".to_string(),
            },
            other => TimelineInspection::Invalid {
                reason: format!("Định dạng .{other} không được hỗ trợ"),
            },
        }
    }
}

const SAMPLE_FILES: [&str; 6] = [
    "D:/Phim/BienGioi/Timeline_Tap1_v3.xml",
    "D:/Phim/BienGioi/Timeline_Tap2_v1.fcpxml",
    "D:/Phim/BienGioi/Highlights_Final.drp",
    "D:/Phim/BienGioi/Ghi_chu_quay.txt",
    "D:/Phim/BienGioi/Teaser_30s.xml",
    "D:/Phim/BienGioi/Trailer_Cut_B.xml",
];

/// OS-HOOK (MOCK): thay cho hộp thoại chọn file của hệ điều hành.
///
/// Mỗi lần bấm "Chọn file…" trả về 2 file mẫu kế tiếp (có cả file sai định dạng), và
/// sau 3 lần sẽ lặp lại để thấy cách giao diện xử lý file trùng.
pub fn pick_timeline_files() -> Vec<PathBuf> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    let start = NEXT.fetch_add(2, Ordering::Relaxed);
    (0..2)
        .map(|offset| PathBuf::from(SAMPLE_FILES[(start + offset) % SAMPLE_FILES.len()]))
        .collect()
}

const SAMPLE_OUTPUT_DIRS: [&str; 3] = [
    "D:/Phim/BienGioi/LLC",
    "E:/Xuat/LosslessCut",
    "C:/Users/Public/Videos/LLC",
];

/// OS-HOOK (MOCK): thay cho hộp thoại chọn thư mục của hệ điều hành.
///
/// Trả về `None` nếu người dùng hủy hộp thoại. Bản giả lập luôn trả về một thư mục mẫu
/// và xoay vòng qua ba thư mục mỗi lần bấm "Chọn thư mục…".
pub fn pick_output_dir() -> Option<PathBuf> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    Some(PathBuf::from(SAMPLE_OUTPUT_DIRS[index % SAMPLE_OUTPUT_DIRS.len()]))
}

/// Băm FNV-1a nhỏ gọn để số clip giả lập ổn định theo tên file.
fn fnv1a(text: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
