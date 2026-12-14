//! DỮ LIỆU HIỂN THỊ (view-model) của peaLLC.
//!
//! Module này là Rust thuần: không import GPUI, không đọc đĩa. Giao diện chỉ *đọc*
//! các struct ở đây; mọi thay đổi đi qua `Controller` (xem `controller.rs`).

use std::collections::VecDeque;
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

/// Dữ kiện về MỘT clip (file media gốc) mà timeline sử dụng. Backend cung cấp (hiện là MOCK);
/// `plan.rs` dùng chúng cùng cấu hình để quyết định xuất hay bỏ qua.
#[derive(Clone, Debug)]
pub struct ClipFacts {
    /// Tên file media, ví dụ `A001_C012.mov`.
    pub name: String,
    /// Đường dẫn file gốc như ghi trong XML.
    pub source: PathBuf,
    /// File gốc có thực sự tồn tại trên ổ cứng không.
    pub source_found: bool,
    pub size_mb: f64,
    /// Tổng thời lượng của file gốc (giây).
    pub total_secs: f64,
    /// Các đoạn được dùng trên timeline (giây), sắp theo thời gian.
    pub segments: Vec<(f64, f64)>,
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
    /// Các clip tìm thấy trong timeline (rỗng nếu file không hợp lệ).
    pub clips: Vec<ClipFacts>,
}

impl TimelineEntry {
    pub fn new(id: TimelineId, path: PathBuf, status: TimelineStatus, clips: Vec<ClipFacts>) -> Self {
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
            clips,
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
// Chuyển đổi sang LosslessCut (.llc): cấu hình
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
/// Mỗi bộ lọc diễn đạt ĐIỀU KIỆN ĐỂ CLIP ĐƯỢC XUẤT; clip không thỏa thì bị bỏ qua.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    /// Dung lượng file gốc lớn hơn một mức (MB).
    MinSize,
    /// Tỷ lệ thời lượng đã dùng không quá một mức (%).
    MaxUsedRatio,
    /// Số đoạn cắt (sau khi gộp) ít hơn một con số.
    MaxSegments,
    /// Có file gốc thực tế trên ổ cứng.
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

    /// Tên ngắn kèm phép so sánh, đứng ngay trước ô nhập số.
    pub fn short_name(self) -> &'static str {
        match self {
            FilterKind::MinSize => "Dung lượng >",
            FilterKind::MaxUsedRatio => "Đã dùng ≤",
            FilterKind::MaxSegments => "Số đoạn <",
            FilterKind::SourceExists => "File gốc",
        }
    }

    /// Đơn vị đứng sau ô nhập số; rỗng nếu bộ lọc không có ô nhập.
    pub fn trail(self) -> &'static str {
        match self {
            FilterKind::MinSize => "MB",
            FilterKind::MaxUsedRatio => "%",
            FilterKind::MaxSegments => "đoạn",
            FilterKind::SourceExists => "",
        }
    }

    /// Ghi chú thay cho ô nhập ở bộ lọc chỉ bật/tắt.
    pub fn static_note(self) -> &'static str {
        match self {
            FilterKind::SourceExists => "có trên ổ cứng",
            _ => "",
        }
    }

    /// Giải thích đầy đủ, hiện trong tooltip của biểu tượng thông tin.
    pub fn tooltip(self) -> &'static str {
        match self {
            FilterKind::MinSize => "Chỉ xuất .llc nếu file media gốc lớn hơn mức dung lượng này (MB).",
            FilterKind::MaxUsedRatio => {
                "Bỏ qua clip đã dùng quá mức % này so với thời lượng gốc, vì cắt gọn cũng tiết kiệm được ít."
            }
            FilterKind::MaxSegments => "Chỉ xuất .llc nếu số đoạn cắt (sau khi gộp) ít hơn con số này.",
            FilterKind::SourceExists => {
                "Chỉ xuất .llc nếu tìm thấy file media gốc trên ổ cứng theo đường dẫn ghi trong XML."
            }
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
pub struct FilterSetting {
    pub enabled: bool,
    pub value: f64,
}

/// Toàn bộ tùy chọn của tính năng chuyển đổi sang .llc.
#[derive(Clone, Debug)]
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
// Chuyển đổi sang .llc: góc nhìn, xem trước, tiến trình, kết quả
// ---------------------------------------------------------------------------

/// Ba góc nhìn của trang Chuyển đổi LLC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertView {
    Config,
    Preview,
    Result,
}

impl ConvertView {
    pub const ALL: [ConvertView; 3] = [ConvertView::Config, ConvertView::Preview, ConvertView::Result];

    pub fn label(self) -> &'static str {
        match self {
            ConvertView::Config => "Cấu hình",
            ConvertView::Preview => "Xem trước",
            ConvertView::Result => "Kết quả",
        }
    }

    pub fn element_id(self) -> &'static str {
        match self {
            ConvertView::Config => "convert-view-config",
            ConvertView::Preview => "convert-view-preview",
            ConvertView::Result => "convert-view-result",
        }
    }
}

/// Nhóm clip hiển thị ở góc nhìn Xem trước.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewFilter {
    All,
    Export,
    Skipped,
}

impl PreviewFilter {
    pub const ALL: [PreviewFilter; 3] = [PreviewFilter::All, PreviewFilter::Export, PreviewFilter::Skipped];

    pub fn label(self) -> &'static str {
        match self {
            PreviewFilter::All => "Tất cả",
            PreviewFilter::Export => "Sẽ xuất",
            PreviewFilter::Skipped => "Bỏ qua",
        }
    }

    pub fn element_id(self) -> &'static str {
        match self {
            PreviewFilter::All => "preview-filter-all",
            PreviewFilter::Export => "preview-filter-export",
            PreviewFilter::Skipped => "preview-filter-skipped",
        }
    }
}

/// Một việc xuất file `.llc`, đã quyết định xong nơi lưu và các đoạn cắt.
#[derive(Clone, Debug)]
pub struct ExportJob {
    pub clip_name: String,
    /// Đường dẫn đầy đủ của file `.llc` sẽ ghi.
    pub output: PathBuf,
    /// Các đoạn cắt (giây) sau khi cộng khoảng an toàn và gộp.
    #[allow(dead_code)] // BACKEND: backend thật ghi các đoạn này vào file .llc.
    pub segments: Vec<(f64, f64)>,
}

/// Một dòng trong nhật ký hoạt động.
#[derive(Clone, Debug)]
pub struct LogLine {
    pub tone: Tone,
    pub text: String,
}

impl LogLine {
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }
}

/// Tiến trình của một lần chuyển đổi đang chạy.
#[derive(Clone, Debug)]
pub struct RunProgress {
    pub queue: VecDeque<ExportJob>,
    pub total: usize,
    pub done: usize,
    pub created: usize,
    /// Clip bị bỏ qua do bộ lọc.
    pub skipped: usize,
    pub warnings: usize,
    pub log: Vec<LogLine>,
    first_dir: Option<PathBuf>,
    mixed_dirs: bool,
}

impl RunProgress {
    pub fn new(jobs: Vec<ExportJob>, skipped: usize, warnings: usize, log: Vec<LogLine>) -> Self {
        Self {
            total: jobs.len(),
            queue: jobs.into(),
            done: 0,
            created: 0,
            skipped,
            warnings,
            log,
            first_dir: None,
            mixed_dirs: false,
        }
    }

    /// Ghi nhận thư mục của một file vừa xuất, để biết các file có cùng nằm một thư mục không.
    pub fn note_output(&mut self, output: &Path) {
        let Some(dir) = output.parent() else {
            return;
        };
        if self.first_dir.is_none() {
            self.first_dir = Some(dir.to_path_buf());
        } else if self.first_dir.as_deref() != Some(dir) {
            self.mixed_dirs = true;
        }
    }

    pub fn into_report(self, cancelled: bool) -> ConvertReport {
        ConvertReport {
            total: self.total,
            created: self.created,
            skipped: self.skipped,
            warnings: self.warnings,
            log: self.log,
            common_dir: if self.mixed_dirs { None } else { self.first_dir },
            cancelled,
        }
    }
}

/// Kết quả một lần chuyển đổi đã kết thúc (hoặc bị hủy giữa chừng).
#[derive(Clone, Debug)]
pub struct ConvertReport {
    pub total: usize,
    pub created: usize,
    pub skipped: usize,
    pub warnings: usize,
    pub log: Vec<LogLine>,
    /// Thư mục chung của mọi file vừa tạo; `None` nếu các file nằm rải rác nhiều thư mục.
    pub common_dir: Option<PathBuf>,
    pub cancelled: bool,
}

#[derive(Clone, Debug, Default)]
pub enum ConvertRun {
    #[default]
    Idle,
    Running(RunProgress),
    Finished(ConvertReport),
}

impl ConvertRun {
    pub fn is_running(&self) -> bool {
        matches!(self, ConvertRun::Running(_))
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
    pub convert_view: ConvertView,
    pub preview_filter: PreviewFilter,
    pub run: ConvertRun,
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
            convert_view: ConvertView::Config,
            preview_filter: PreviewFilter::All,
            run: ConvertRun::Idle,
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
