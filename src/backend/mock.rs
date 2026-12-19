//! MOCK: backend giả lập.
//!
//! Không đọc đĩa. Mô phỏng một "ổ đĩa" cố định (xem `catalog`) gồm vài trăm file footage, rồi:
//! - timeline giả lập dùng một phần các file đó (cùng một tên file luôn ra cùng danh sách clip);
//! - quét thư mục trả về các file nằm trong thư mục được chọn.
//! Nhờ vậy phần Chuyển đổi LLC và phần Dọn dẹp clip nhìn thấy cùng một dữ liệu và kết quả đối
//! chiếu có ý nghĩa. Xóa module này khi đã có backend thật.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Backend, ExportOutcome, MoveOutcome, TimelineInspection};
use crate::paths;
use crate::state::{ClipFacts, ExportJob, MediaFile, MoveJob, Sidecar};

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

    fn move_to_holding(&self, job: &MoveJob) -> MoveOutcome {
        // Khoảng 2% thất bại để thấy cách giao diện báo lỗi từng clip.
        if fnv1a(&job.name) % 53 == 5 {
            MoveOutcome::Failed("File đang được ứng dụng khác sử dụng".to_string())
        } else {
            MoveOutcome::Moved
        }
    }

    fn list_media(&self, folder: &Path) -> Vec<MediaFile> {
        let found: Vec<MediaFile> = catalog()
            .into_iter()
            .map(|entry| entry.file)
            .filter(|file| paths::is_ancestor(folder, &file.path))
            .collect();

        if found.is_empty() {
            mock_unknown_folder(folder)
        } else {
            found
        }
    }
}

// ---------------------------------------------------------------------------
// "Ổ đĩa" giả lập
// ---------------------------------------------------------------------------

/// Một file trong ổ đĩa giả lập, kèm thời lượng (chỉ để dựng dữ kiện clip cho timeline).
struct CatalogEntry {
    file: MediaFile,
    total_secs: f64,
}

/// Thư mục gốc, chữ cái đầu tên clip, và số cuộn quay của từng thư mục.
const CATALOG_ROOTS: [(&str, char, u32); 3] = [
    ("D:/Footage/Cam_A", 'A', 3),
    ("D:/Footage/Cam_B", 'B', 2),
    ("E:/Rushes/Drone", 'D', 2),
];

/// Toàn bộ file của ổ đĩa giả lập (khoảng 400 file), cố định giữa các lần gọi. File nằm trong
/// các thư mục con `Day1..Day3` và một phần có file đi kèm.
fn catalog() -> Vec<CatalogEntry> {
    let mut entries = Vec::new();

    for &(root, prefix, reels) in &CATALOG_ROOTS {
        let mut rng = Rng::new(fnv1a(root));
        for reel in 1..=reels {
            let clips = 40 + rng.next() % 30;
            for n in 1..=clips {
                let stem = format!("{prefix}{reel:03}_C{n:03}");
                let day = 1 + (reel + n / 25) % 3;
                let size_roll = rng.unit();
                let length_roll = rng.unit();

                let mut sidecars = Vec::new();
                if rng.next() % 3 != 0 {
                    sidecars.push(Sidecar {
                        name: format!("{stem}M01.XML"),
                        size_mb: 0.01,
                    });
                }
                if rng.next() % 4 == 0 {
                    sidecars.push(Sidecar {
                        name: format!("{stem}.THM"),
                        size_mb: 0.03,
                    });
                }
                if rng.next() % 9 == 0 {
                    sidecars.push(Sidecar {
                        name: format!("{stem}.srt"),
                        size_mb: 0.01,
                    });
                }

                entries.push(CatalogEntry {
                    file: MediaFile {
                        path: PathBuf::from(format!("{root}/Day{day}/{stem}.mov")),
                        // Phân bố lệch về phía nhỏ: nhiều clip ngắn và nhẹ, ít clip dài và nặng.
                        size_mb: 30.0 + size_roll * size_roll * 7000.0,
                        sidecars,
                    },
                    total_secs: 8.0 + length_roll * length_roll * 900.0,
                });
            }
        }
    }

    entries
}

/// Thư mục không thuộc ổ đĩa giả lập (ví dụ thư mục thật người dùng thả vào): trả về vài chục
/// file mẫu, không file nào được timeline nào dùng.
fn mock_unknown_folder(folder: &Path) -> Vec<MediaFile> {
    let mut rng = Rng::new(fnv1a(&folder.to_string_lossy()));

    (1..=30)
        .map(|n| {
            let roll = rng.unit();
            MediaFile {
                path: folder.join(format!("Clip_{n:03}.mov")),
                size_mb: 30.0 + roll * roll * 4000.0,
                sidecars: Vec::new(),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Dữ kiện clip của timeline giả lập
// ---------------------------------------------------------------------------

/// Sinh danh sách clip của một timeline: chọn ngẫu nhiên (ổn định theo tên) `count` file khác
/// nhau từ ổ đĩa giả lập, cộng thêm vài clip trỏ tới file không còn trên ổ cứng (thư mục `F:`
/// ngoại tuyến) để thử bộ lọc "file gốc có trên ổ cứng".
fn mock_clips(timeline_name: &str, count: u32) -> Vec<ClipFacts> {
    let catalog = catalog();
    let mut rng = Rng::new(fnv1a(timeline_name));

    // Chọn `take` file khác nhau bằng xáo trộn từng phần (Fisher-Yates).
    let take = (count as usize).min(catalog.len());
    let mut order: Vec<usize> = (0..catalog.len()).collect();
    for i in 0..take {
        let j = i + (rng.next() as usize) % (order.len() - i);
        order.swap(i, j);
    }

    let mut clips = Vec::with_capacity(take + take / 12 + 1);
    for &index in &order[..take] {
        let entry = &catalog[index];
        clips.push(ClipFacts {
            segments: mock_segments(&mut rng, entry.total_secs),
            source: entry.file.path.clone(),
            name: file_name(&entry.file.path),
            source_found: true,
            size_mb: entry.file.size_mb,
            total_secs: entry.total_secs,
        });
    }

    let offline = (take / 12).max(1);
    for k in 1..=offline {
        let reel = 1 + rng.next() % 9;
        let name = format!("Z{reel:03}_C{k:03}.mov");
        let total_secs = 8.0 + rng.unit() * rng.unit() * 900.0;
        clips.push(ClipFacts {
            segments: mock_segments(&mut rng, total_secs),
            source: PathBuf::from(format!("F:/Offline/{name}")),
            name,
            source_found: false,
            size_mb: 200.0 + rng.unit() * 2000.0,
            total_secs,
        });
    }

    clips
}

/// Các đoạn được dùng trên timeline: chọn ngẫu nhiên các điểm cắt rồi ghép cặp thành những
/// đoạn không chồng nhau.
fn mock_segments(rng: &mut Rng, total_secs: f64) -> Vec<(f64, f64)> {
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
    segments
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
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

/// OS-HOOK (MOCK): thay cho hộp thoại chọn thư mục xuất file `.llc`.
///
/// Trả về `None` nếu người dùng hủy hộp thoại. Bản giả lập luôn trả về một thư mục mẫu
/// và xoay vòng qua ba thư mục mỗi lần bấm "Chọn thư mục…".
pub fn pick_output_dir() -> Option<PathBuf> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    Some(PathBuf::from(SAMPLE_OUTPUT_DIRS[index % SAMPLE_OUTPUT_DIRS.len()]))
}

const SAMPLE_SCAN_FOLDERS: [&str; 5] = [
    "D:/Footage/Cam_A",
    "D:/Footage/Cam_B",
    "E:/Rushes/Drone",
    // Hai thư mục cuối lồng vào các thư mục trước, để thấy cảnh báo trùng cha-con.
    "D:/Footage",
    "D:/Footage/Cam_A/Day1",
];

/// OS-HOOK (MOCK): thay cho hộp thoại chọn thư mục footage cần rà soát.
///
/// Trả về `None` nếu người dùng hủy hộp thoại. Bản giả lập xoay vòng qua năm thư mục mẫu; ba
/// thư mục đầu là ba "ổ footage", hai thư mục sau cố tình lồng vào chúng.
pub fn pick_scan_folder() -> Option<PathBuf> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    Some(PathBuf::from(SAMPLE_SCAN_FOLDERS[index % SAMPLE_SCAN_FOLDERS.len()]))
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
