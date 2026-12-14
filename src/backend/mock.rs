//! MOCK: backend giả lập.
//!
//! Không đọc nội dung file; chỉ dựa vào tên và phần mở rộng để tạo kết quả ổn định
//! (cùng một tên file luôn ra cùng danh sách clip). Xóa module này khi đã có backend thật.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Backend, ExportOutcome, TimelineInspection};
use crate::state::{ClipFacts, ExportJob};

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
                let count = 12 + fnv1a(&name) % 160;
                TimelineInspection::Valid {
                    clips: mock_clips(&name, count),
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

    fn export_llc(&self, job: &ExportJob) -> ExportOutcome {
        // Khoảng 8% ghi đè, 3% lỗi, còn lại tạo mới: đủ để thấy cả ba kiểu dòng nhật ký.
        match fnv1a(&job.clip_name) % 37 {
            0..=2 => ExportOutcome::Overwrote,
            3 => ExportOutcome::Failed("Không có quyền ghi vào thư mục".to_string()),
            _ => ExportOutcome::Created,
        }
    }
}

// ---------------------------------------------------------------------------
// Dữ liệu clip giả lập
// ---------------------------------------------------------------------------

const FOOTAGE_FOLDERS: [&str; 3] = ["D:/Footage/Cam_A", "D:/Footage/Cam_B", "E:/Rushes/Drone"];

/// Sinh danh sách clip giả lập, ổn định theo tên file timeline.
fn mock_clips(timeline_name: &str, count: u32) -> Vec<ClipFacts> {
    let mut rng = Rng::new(fnv1a(timeline_name));
    let prefix = timeline_name
        .chars()
        .find(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .unwrap_or('A');
    let reel = 1 + rng.next() % 9;

    (1..=count)
        .map(|n| {
            let name = format!("{prefix}{reel:03}_C{n:03}.mov");

            // Phân bố lệch về phía nhỏ: nhiều clip ngắn và nhẹ, ít clip dài và nặng.
            let size_roll = rng.unit();
            let length_roll = rng.unit();
            let size_mb = 30.0 + size_roll * size_roll * 7000.0;
            let total_secs = 8.0 + length_roll * length_roll * 900.0;

            // Chọn ngẫu nhiên các điểm cắt rồi ghép cặp thành những đoạn không chồng nhau.
            let segment_count = 1 + (rng.next() % 6) as usize;
            let mut cuts: Vec<f64> = (0..segment_count * 2)
                .map(|_| rng.unit() * total_secs)
                .collect();
            cuts.sort_by(|a, b| a.total_cmp(b));
            let mut segments: Vec<(f64, f64)> = cuts
                .chunks(2)
                .map(|pair| (pair[0], pair[1]))
                .filter(|(start, end)| end - start >= 0.5)
                .collect();
            if segments.is_empty() {
                segments.push((0.0, total_secs.min(2.0)));
            }

            let folder = FOOTAGE_FOLDERS[(rng.next() as usize) % FOOTAGE_FOLDERS.len()];
            let source_found = rng.next() % 10 != 0;

            ClipFacts {
                source: PathBuf::from(format!("{folder}/{name}")),
                name,
                source_found,
                size_mb,
                total_secs,
                segments,
            }
        })
        .collect()
}

/// Bộ sinh số giả ngẫu nhiên xorshift32: đủ cho dữ liệu mẫu, không cần thêm thư viện.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// Số thực trong khoảng 0..=1.
    fn unit(&mut self) -> f64 {
        f64::from(self.next()) / f64::from(u32::MAX)
    }
}

// ---------------------------------------------------------------------------
// Hộp thoại hệ điều hành giả lập
// ---------------------------------------------------------------------------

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

/// Băm FNV-1a nhỏ gọn để dữ liệu giả lập ổn định theo tên.
fn fnv1a(text: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
