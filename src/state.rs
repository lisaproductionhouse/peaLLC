//! DỮ LIỆU HIỂN THỊ (view-model) của peaLLC.
//!
//! Module này là Rust thuần: không import GPUI, không đọc đĩa. Giao diện chỉ *đọc*
//! các struct ở đây; mọi thay đổi đi qua `Controller` (xem `controller.rs`).

use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------
// Trang
// ---------------------------------------------------------------------------

/// Hai trang chính, chuyển bằng thanh ở đáy cửa sổ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Convert,
    Cleanup,
}

impl Page {
    pub const ALL: [Page; 2] = [Page::Convert, Page::Cleanup];

    pub fn element_id(self) -> &'static str {
        match self {
            Page::Convert => "page-convert",
            Page::Cleanup => "page-cleanup",
        }
    }

    /// Nhãn ngắn trên thanh chuyển trang.
    pub fn label(self) -> &'static str {
        match self {
            Page::Convert => "Chuyển đổi LLC",
            Page::Cleanup => "Dọn dẹp clip",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Convert => "Chuyển đổi sang LosslessCut",
            Page::Cleanup => "Dọn dẹp clip không dùng",
        }
    }

    /// Một dòng mô tả dưới tiêu đề trang.
    pub fn description(self) -> &'static str {
        match self {
            Page::Convert => "Tạo file .llc từ những đoạn footage thực sự được dùng trên timeline.",
            Page::Cleanup => "Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn.",
        }
    }
}

// ---------------------------------------------------------------------------
// Nguồn dữ liệu chung: các file timeline đã nạp
// ---------------------------------------------------------------------------

/// Mã định danh của một timeline trong phiên làm việc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimelineId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimelineStatus {
    /// BACKEND: backend thật đặt trạng thái này khi đang đọc file nặng (chạy nền).
    #[allow(dead_code)]
    Reading,
    /// File hợp lệ, kèm số clip tìm thấy.
    Valid { clip_count: u32 },
    /// File không dùng được; `reason` là một dòng tiếng Việt hiển thị cho người dùng.
    Warning { reason: String },
}

/// Một file timeline đã nạp vào phiên làm việc.
#[derive(Clone, Debug)]
pub struct TimelineEntry {
    pub id: TimelineId,
    pub path: PathBuf,
    pub file_name: String,
    /// Phần mở rộng viết hoa để hiện làm nhãn: "XML", "FCPXML", "DRP"...
    pub kind: String,
    pub status: TimelineStatus,
}

impl TimelineEntry {
    pub fn new(id: TimelineId, path: PathBuf, status: TimelineStatus) -> Self {
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let kind = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_uppercase())
            .unwrap_or_else(|| "FILE".to_string());

        Self {
            id,
            path,
            file_name,
            kind,
            status,
        }
    }
}

/// Số liệu tổng hợp từ mọi timeline đã nạp ("gộp dữ liệu").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceSummary {
    pub total: usize,
    pub valid: usize,
    pub warnings: usize,
    pub clips: u32,
}

// ---------------------------------------------------------------------------
// Thông báo ở thanh dưới cùng
// ---------------------------------------------------------------------------

/// Sắc thái của một thông báo; giao diện quyết định màu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // `Danger` sẽ dùng từ các chặng sau (lỗi ghi file, lỗi quyền truy cập...).
pub enum Tone {
    Info,
    Success,
    Warning,
    Danger,
}

/// Dòng trạng thái hiện ở thanh dưới cùng.
#[derive(Clone, Debug)]
pub struct StatusMessage {
    pub tone: Tone,
    pub text: String,
}

impl StatusMessage {
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }
}

// ---------------------------------------------------------------------------
// Chặng 2: cấu hình chuyển đổi sang LosslessCut (.llc)
// ---------------------------------------------------------------------------

/// Quy cách của một ô nhập số: giới hạn, bước nhảy, giá trị mặc định, số chữ số thập phân.
#[derive(Clone, Copy, Debug)]
pub struct NumberSpec {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
    pub decimals: usize,
}

impl NumberSpec {
    pub fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.min, self.max)
    }

    /// Chữ hiển thị trong ô nhập, ví dụ `0.00` hoặc `500`.
    pub fn format(&self, value: f64) -> String {
        format!("{:.*}", self.decimals, value)
    }
}

/// Khoảng an toàn (giây) cộng thêm trước điểm vào / sau điểm ra.
pub const EXTEND_SPEC: NumberSpec = NumberSpec {
    min: 0.0,
    max: 600.0,
    step: 0.1,
    default: 0.0,
    decimals: 2,
};

const MIN_SIZE_SPEC: NumberSpec = NumberSpec {
    min: 1.0,
    max: 1_048_576.0,
    step: 50.0,
    default: 500.0,
    decimals: 0,
};

const MAX_USED_SPEC: NumberSpec = NumberSpec {
    min: 1.0,
    max: 100.0,
    step: 5.0,
    default: 90.0,
    decimals: 0,
};

const MAX_SEGMENTS_SPEC: NumberSpec = NumberSpec {
    min: 1.0,
    max: 999.0,
    step: 1.0,
    default: 10.0,
    decimals: 0,
};

/// Hai đầu của một đoạn cắt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtendEdge {
    /// Trước điểm vào.
    In,
    /// Sau điểm ra.
    Out,
}

/// Bốn bộ lọc loại trừ clip không cần cắt (mặc định tắt cả bốn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    /// Chỉ cắt nếu file gốc lớn hơn một mức dung lượng (MB).
    MinSize,
    /// Bỏ qua nếu clip đã được dùng quá một tỷ lệ thời lượng (%).
    MaxUsedRatio,
    /// Chỉ cắt nếu số đoạn cắt (sau khi gộp) ít hơn một con số.
    MaxSegments,
    /// Chỉ cắt nếu tìm thấy file gốc thực tế trên ổ cứng.
    SourceExists,
}

impl FilterKind {
    pub const ALL: [FilterKind; 4] = [
        FilterKind::MinSize,
        FilterKind::MaxUsedRatio,
        FilterKind::MaxSegments,
        FilterKind::SourceExists,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Phần câu đứng TRƯỚC ô nhập số (hoặc cả câu nếu bộ lọc không có ô nhập).
    pub fn lead(self) -> &'static str {
        match self {
            FilterKind::MinSize => "Chỉ cắt file lớn hơn",
            FilterKind::MaxUsedRatio => "Bỏ qua clip đã dùng quá",
            FilterKind::MaxSegments => "Chỉ cắt khi số phân đoạn ít hơn",
            FilterKind::SourceExists => "Chỉ cắt khi tìm thấy file gốc trên ổ cứng",
        }
    }

    /// Phần câu đứng SAU ô nhập số (đơn vị); rỗng nếu không có.
    pub fn trail(self) -> &'static str {
        match self {
            FilterKind::MinSize => "MB",
            FilterKind::MaxUsedRatio => "% thời lượng gốc",
            FilterKind::MaxSegments | FilterKind::SourceExists => "",
        }
    }

    /// Quy cách ô nhập số; `None` nếu bộ lọc chỉ bật/tắt.
    pub fn spec(self) -> Option<NumberSpec> {
        match self {
            FilterKind::MinSize => Some(MIN_SIZE_SPEC),
            FilterKind::MaxUsedRatio => Some(MAX_USED_SPEC),
            FilterKind::MaxSegments => Some(MAX_SEGMENTS_SPEC),
            FilterKind::SourceExists => None,
        }
    }
}

/// Trạng thái của một bộ lọc.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)] // BACKEND (Chặng 3): lệnh xuất .llc sẽ đọc `value`.
pub struct FilterSetting {
    pub enabled: bool,
    pub value: f64,
}

/// Toàn bộ tùy chọn của tính năng chuyển đổi sang .llc.
#[derive(Clone, Debug)]
#[allow(dead_code)] // BACKEND (Chặng 3): lệnh xuất .llc sẽ đọc các giá trị này.
pub struct ConvertSettings {
    /// Giây cộng thêm trước điểm vào của mỗi đoạn cắt.
    pub extend_in: f64,
    /// Giây cộng thêm sau điểm ra của mỗi đoạn cắt.
    pub extend_out: f64,
    filters: [FilterSetting; 4],
    /// Lưu mỗi file .llc cạnh file media gốc của nó (mặc định bật).
    pub save_next_to_source: bool,
    /// Thư mục xuất dự phòng (khi bật lưu cạnh file gốc) hoặc thư mục chung (khi tắt).
    pub fallback_dir: Option<PathBuf>,
}

impl ConvertSettings {
    pub fn new() -> Self {
        Self {
            extend_in: EXTEND_SPEC.default,
            extend_out: EXTEND_SPEC.default,
            filters: FilterKind::ALL.map(|kind| FilterSetting {
                enabled: false,
                value: kind.spec().map_or(0.0, |spec| spec.default),
            }),
            save_next_to_source: true,
            fallback_dir: None,
        }
    }

    pub fn filter(&self, kind: FilterKind) -> FilterSetting {
        self.filters[kind.index()]
    }

    pub fn filter_mut(&mut self, kind: FilterKind) -> &mut FilterSetting {
        &mut self.filters[kind.index()]
    }

    /// Số bộ lọc đang bật; giao diện hiện số này để người dùng hiểu vì sao file xuất ra ít hơn dự kiến.
    pub fn active_filters(&self) -> usize {
        self.filters.iter().filter(|filter| filter.enabled).count()
    }

    /// Tắt lưu cạnh file gốc mà chưa chọn thư mục xuất thì không có chỗ để lưu.
    pub fn needs_output_dir(&self) -> bool {
        !self.save_next_to_source && self.fallback_dir.is_none()
    }
}

// ---------------------------------------------------------------------------
// Trạng thái toàn ứng dụng
// ---------------------------------------------------------------------------

/// Toàn bộ trạng thái mà giao diện cần để vẽ.
pub struct AppState {
    pub page: Page,
    pub timelines: Vec<TimelineEntry>,
    pub convert: ConvertSettings,
    pub status: StatusMessage,
    /// `true` khi đang chạy backend giả lập (hiện nhãn "Giả lập").
    pub mock_mode: bool,
    next_id: u64,
}

impl AppState {
    pub fn new(mock_mode: bool) -> Self {
        Self {
            page: Page::Convert,
            timelines: Vec::new(),
            convert: ConvertSettings::new(),
            status: StatusMessage::new(Tone::Info, "Sẵn sàng. Hãy nạp file timeline để bắt đầu."),
            mock_mode,
            next_id: 0,
        }
    }

    pub fn next_timeline_id(&mut self) -> TimelineId {
        self.next_id += 1;
        TimelineId(self.next_id)
    }

    pub fn has_path(&self, path: &Path) -> bool {
        self.timelines.iter().any(|entry| entry.path.as_path() == path)
    }

    pub fn summary(&self) -> SourceSummary {
        let mut summary = SourceSummary {
            total: self.timelines.len(),
            ..SourceSummary::default()
        };

        for entry in &self.timelines {
            match &entry.status {
                TimelineStatus::Valid { clip_count } => {
                    summary.valid += 1;
                    summary.clips += clip_count;
                }
                TimelineStatus::Warning { .. } => summary.warnings += 1,
                TimelineStatus::Reading => {}
            }
        }

        summary
    }
}
