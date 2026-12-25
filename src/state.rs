//! DỮ LIỆU HIỂN THỊ (view-model) của peaLLC.
//!
//! Module này là Rust thuần: không import GPUI, không đọc đĩa. Giao diện chỉ *đọc*
//! các struct ở đây; mọi thay đổi đi qua `Controller` (xem `controller.rs`).

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

use crate::paths;
use crate::plan::PlanSet;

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
    /// Đang đọc file ở luồng nền.
    Reading,
    /// File hợp lệ, kèm số clip tìm thấy.
    Valid { clip_count: u32 },
    /// File không dùng được; `reason` là một dòng tiếng Việt hiển thị cho người dùng.
    Warning { reason: String },
}

/// Dữ kiện về MỘT clip (file media gốc) mà timeline sử dụng. Backend cung cấp;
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
    /// Mọi file media được khai báo trong timeline (kể cả audio): coi là đã dùng khi dọn dẹp.
    pub referenced: Vec<PathBuf>,
    /// Cảnh báo và ghi chú khi đọc file, hiện trong nhật ký chuyển đổi.
    pub notes: Vec<LogLine>,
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
            referenced: Vec::new(),
            notes: Vec::new(),
        }
    }
}

/// Một đợt nạp timeline đang đọc ở luồng nền, để tổng kết một lần khi đọc xong hết.
#[derive(Clone, Debug, Default)]
pub struct ImportBatch {
    pub ids: Vec<TimelineId>,
    /// File bị bỏ qua vì đã có trong danh sách.
    pub skipped: usize,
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
    // Tối đa 5 chữ số (khoảng 98 GB) để ô nhập hiển thị đủ.
    max: 99_999.0,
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

    /// Tên dùng trong file thiết lập (xem `settings.rs`).
    pub fn key(self) -> &'static str {
        match self {
            FilterKind::MinSize => "min_size",
            FilterKind::MaxUsedRatio => "max_used_ratio",
            FilterKind::MaxSegments => "max_segments",
            FilterKind::SourceExists => "source_exists",
        }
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
            FilterKind::MaxSegments | FilterKind::SourceExists => "",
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
    /// Tên thư mục con trong thư mục xuất, khi phải tách các clip trùng tên.
    pub subfolder: Option<String>,
    /// Các đoạn cắt (giây) sau khi cộng khoảng an toàn và gộp.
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
    /// Người dùng bấm Hủy: dừng sau khi file đang ghi xong.
    pub cancel_requested: bool,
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
            cancel_requested: false,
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
// Dọn dẹp clip: thư mục rà soát, quét, kết quả quét
// ---------------------------------------------------------------------------

/// Mã định danh của một thư mục rà soát.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FolderId(pub u64);

/// Một thư mục người dùng chọn để rà soát clip thừa.
#[derive(Clone, Debug)]
pub struct ScanFolder {
    pub id: FolderId,
    pub path: PathBuf,
    /// Số file quét được ở lần quét gần nhất; `None` nếu chưa quét.
    pub last_files: Option<usize>,
}

/// Ba góc nhìn của trang Dọn dẹp clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupView {
    Folders,
    Review,
    Result,
}

impl CleanupView {
    pub const ALL: [CleanupView; 3] = [CleanupView::Folders, CleanupView::Review, CleanupView::Result];

    pub fn label(self) -> &'static str {
        match self {
            CleanupView::Folders => "Thư mục",
            CleanupView::Review => "Clip thừa",
            CleanupView::Result => "Kết quả",
        }
    }

    pub fn element_id(self) -> &'static str {
        match self {
            CleanupView::Folders => "cleanup-view-folders",
            CleanupView::Review => "cleanup-view-review",
            CleanupView::Result => "cleanup-view-result",
        }
    }
}

/// File đi kèm một clip (metadata `.xml`, ảnh nhỏ `.thm`, phụ đề `.srt`...).
#[derive(Clone, Debug)]
pub struct Sidecar {
    pub name: String,
    pub size_mb: f64,
}

/// Một file tìm thấy khi quét một thư mục (video, audio, ảnh hoặc file khác), cùng các file đi
/// kèm của nó. Backend cung cấp.
#[derive(Clone, Debug)]
pub struct MediaFile {
    pub path: PathBuf,
    pub size_mb: f64,
    pub sidecars: Vec<Sidecar>,
    /// `true` nếu là video, audio hoặc ảnh. File khác vẫn được rà soát nhưng không tính vào tỷ
    /// lệ cảnh báo "chưa dùng".
    pub media: bool,
}

/// Một clip được xác định là chưa từng dùng trên bất kỳ timeline nào đã nạp.
#[derive(Clone, Debug)]
pub struct UnusedClip {
    /// Thư mục rà soát "sở hữu" clip này (nơi sẽ có thư mục `_ChuaSuDung`).
    pub folder: FolderId,
    pub path: PathBuf,
    pub name: String,
    pub size_mb: f64,
    pub sidecars: Vec<Sidecar>,
    /// Như `MediaFile::media`.
    pub media: bool,
}

impl UnusedClip {
    pub fn from_file(folder: FolderId, file: MediaFile) -> Self {
        let name = file
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| file.path.to_string_lossy().into_owned());

        Self {
            folder,
            path: file.path,
            name,
            size_mb: file.size_mb,
            sidecars: file.sidecars,
            media: file.media,
        }
    }

    /// Dung lượng sẽ giải phóng: clip cùng các file đi kèm.
    pub fn total_mb(&self) -> f64 {
        self.size_mb + self.sidecars.iter().map(|sidecar| sidecar.size_mb).sum::<f64>()
    }
}

/// Tập clip đã dùng trên các timeline, để đối chiếu với file quét được.
///
/// Một file được coi là ĐÃ DÙNG nếu trùng đường dẫn hoặc trùng tên file (không phân biệt hoa
/// thường). Khớp theo tên là cách làm thận trọng: đường dẫn trong XML thường khác ổ đĩa hay
/// kiểu gạch so với nơi file thực sự nằm, và thà bỏ sót một clip thừa còn hơn đánh dấu nhầm
/// một clip đang dùng.
#[derive(Clone, Debug, Default)]
pub struct UsedSet {
    paths: HashSet<String>,
    names: HashSet<String>,
    sequences: HashSet<FrameSequence>,
}

impl UsedSet {
    pub fn insert(&mut self, path: &Path) {
        self.paths.insert(paths::normalize(path));
        let name = paths::file_name_lower(path);
        self.sequences.extend(FrameSequence::parse(&name));
        self.names.insert(name);
    }

    pub fn contains(&self, path: &Path) -> bool {
        let name = paths::file_name_lower(path);
        self.paths.contains(&paths::normalize(path))
            || self.names.contains(&name)
            || self.sequences.iter().any(|sequence| sequence.contains(&name))
    }
}

/// Định dạng gần như chỉ tồn tại dưới dạng chuỗi khung hình (mỗi khung một file).
const FRAME_EXTENSIONS: &[&str] = &["dpx", "exr", "cin", "tga"];

/// Chuỗi ảnh mà timeline dùng: mọi khung hình của nó đều được coi là đã dùng, nếu không thì
/// trang Dọn dẹp sẽ đề xuất chuyển đi từng khung của một clip đang dùng.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct FrameSequence {
    prefix: String,
    suffix: String,
    /// Khung đầu và khung cuối khi XML ghi rõ dạng `[0001-0100]`; `None` là mọi số.
    frames: Option<(u64, u64)>,
}

impl FrameSequence {
    /// `name` là tên file viết thường lấy từ XML.
    fn parse(name: &str) -> Option<Self> {
        // DaVinci Resolve gọi cả chuỗi bằng một tên, ví dụ `shot.[0001-0100].exr`.
        if let Some((prefix, rest)) = name.rsplit_once('[') {
            if let Some((range, suffix)) = rest.split_once(']') {
                if let Some((first, last)) = range.split_once('-') {
                    if let (Ok(first), Ok(last)) = (first.parse(), last.parse()) {
                        return Some(Self {
                            prefix: prefix.to_string(),
                            suffix: suffix.to_string(),
                            frames: Some((first, last)),
                        });
                    }
                }
            }
        }
        // Có khi XML chỉ ghi khung đầu, ví dụ `shot.0001.dpx`.
        let (stem, extension) = name.rsplit_once('.')?;
        let prefix = stem.trim_end_matches(|c: char| c.is_ascii_digit());
        (FRAME_EXTENSIONS.contains(&extension) && prefix.len() < stem.len()).then(|| Self {
            prefix: prefix.to_string(),
            suffix: format!(".{extension}"),
            frames: None,
        })
    }

    fn contains(&self, name: &str) -> bool {
        name.strip_prefix(&self.prefix)
            .and_then(|rest| rest.strip_suffix(&self.suffix))
            .filter(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
            .is_some_and(|number| match self.frames {
                Some((first, last)) => number
                    .parse::<u64>()
                    .is_ok_and(|frame| (first..=last).contains(&frame)),
                None => true,
            })
    }
}

/// Tiến trình của một lần quét đang chạy.
#[derive(Clone, Debug)]
pub struct ScanProgress {
    /// Mã lần quét: kết quả liệt kê của một lần quét đã hủy bị bỏ qua.
    pub id: u64,
    /// Thư mục chưa liệt kê xong (thư mục đầu hàng đang được liệt kê ở luồng nền).
    pub pending: VecDeque<(FolderId, PathBuf)>,
    /// Tổng số thư mục của lần quét.
    pub folders: usize,
    /// Số file đã thấy và số file đã đối chiếu (đối chiếu ngay khi liệt kê xong một thư mục).
    pub total: usize,
    pub done: usize,
    pub used_count: usize,
    /// Trong số file đã thấy, bao nhiêu là video, audio hoặc ảnh.
    pub media_total: usize,
    pub unused: Vec<UnusedClip>,
    /// Số file tìm thấy ở mỗi thư mục (sau khi loại file trùng giữa các thư mục lồng nhau).
    pub folder_files: Vec<(FolderId, usize)>,
    /// Đường dẫn đã thấy, để mỗi file chỉ tính một lần khi các thư mục lồng nhau.
    pub seen: HashSet<String>,
    /// Đóng hộp để `ScanRun` không phình to vì một trường chỉ dùng khi đang quét.
    pub used_set: Box<UsedSet>,
}

impl ScanProgress {
    /// Số thứ tự (từ 1) của thư mục đang liệt kê.
    pub fn current_folder(&self) -> usize {
        (self.folders.saturating_sub(self.pending.len()) + 1).min(self.folders)
    }

    /// Tiến độ 0..=1, tính theo số thư mục đã liệt kê xong.
    pub fn fraction(&self) -> f32 {
        if self.folders == 0 {
            0.0
        } else {
            self.folders.saturating_sub(self.pending.len()) as f32 / self.folders as f32
        }
    }

    /// Dòng mô tả tiến độ. Tổng số file chỉ biết dần khi liệt kê từng thư mục.
    pub fn label(&self) -> String {
        let place = format!("Đang quét thư mục {}/{}…", self.current_folder(), self.folders);
        if self.total == 0 {
            place
        } else {
            format!("{place} đã thấy {} file", self.total)
        }
    }

    pub fn into_report(self, cancelled: bool) -> ScanReport {
        let unused_mb: f64 = self.unused.iter().map(UnusedClip::total_mb).sum();
        ScanReport {
            scanned: self.done,
            used: self.used_count,
            media_scanned: self.media_total,
            unused: self.unused,
            unused_mb,
            folders: self.folders,
            cancelled,
        }
    }
}

/// Kết quả một lần quét đã kết thúc (hoặc bị hủy giữa chừng).
#[derive(Clone, Debug)]
pub struct ScanReport {
    pub scanned: usize,
    pub used: usize,
    /// Trong số file đã quét, bao nhiêu là video, audio hoặc ảnh.
    pub media_scanned: usize,
    pub unused: Vec<UnusedClip>,
    /// Tổng dung lượng giải phóng được nếu dọn hết (clip cùng file đi kèm).
    pub unused_mb: f64,
    pub folders: usize,
    pub cancelled: bool,
}

impl ScanReport {
    /// Tỷ lệ video, audio, ảnh chưa dùng trên tổng số file loại đó đã quét (0..=1). File khác
    /// không tính: timeline không bao giờ dùng chúng nên sẽ làm cảnh báo bật oan.
    pub fn unused_ratio(&self) -> f64 {
        if self.media_scanned == 0 {
            0.0
        } else {
            let unused = self.unused.iter().filter(|clip| clip.media).count();
            unused as f64 / self.media_scanned as f64
        }
    }
}

#[derive(Clone, Debug, Default)]
pub enum ScanRun {
    #[default]
    Idle,
    Running(ScanProgress),
    Finished(ScanReport),
}

impl ScanRun {
    pub fn is_running(&self) -> bool {
        matches!(self, ScanRun::Running(_))
    }
}

// ---------------------------------------------------------------------------
// Dọn dẹp clip: chọn lọc clip thừa và di chuyển vào `_ChuaSuDung`
// ---------------------------------------------------------------------------

/// Nhóm clip hiển thị ở góc nhìn Clip thừa.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReviewFilter {
    #[default]
    All,
    /// Clip đang được chọn để chuyển đi.
    Selected,
    /// Clip đã bỏ chọn, tức là giữ lại.
    Kept,
}

impl ReviewFilter {
    pub const ALL: [ReviewFilter; 3] = [ReviewFilter::All, ReviewFilter::Selected, ReviewFilter::Kept];

    pub fn label(self) -> &'static str {
        match self {
            ReviewFilter::All => "Tất cả",
            ReviewFilter::Selected => "Sẽ chuyển",
            ReviewFilter::Kept => "Giữ lại",
        }
    }

    pub fn element_id(self) -> &'static str {
        match self {
            ReviewFilter::All => "review-filter-all",
            ReviewFilter::Selected => "review-filter-selected",
            ReviewFilter::Kept => "review-filter-kept",
        }
    }
}

/// Trạng thái chọn lọc trong danh sách clip thừa.
#[derive(Clone, Debug, Default)]
pub struct ReviewState {
    /// Theo thứ tự `ScanReport.unused`: clip nào được chọn để di chuyển (mặc định chọn hết).
    /// File đi kèm (sidecar) luôn đi theo clip chính nên không có trạng thái chọn riêng.
    pub selected: Vec<bool>,
    /// Chữ tìm kiếm (tên file hoặc đường dẫn, không phân biệt hoa thường).
    pub query: String,
    pub filter: ReviewFilter,
    /// Chỉ số (trong `ScanReport.unused`) của các clip đang hiển thị sau khi tìm kiếm và lọc.
    pub visible: Vec<usize>,
    /// Đang chờ người dùng xác nhận bước di chuyển cuối cùng.
    pub confirming: bool,
}

impl ReviewState {
    /// Chọn mọi clip của một kết quả quét mới (giữ nguyên chữ tìm kiếm và nhóm lọc).
    pub fn reset(&mut self, report: &ScanReport) {
        self.selected = vec![true; report.unused.len()];
        self.confirming = false;
        self.refresh(report);
    }

    /// Xóa sạch khi kết quả quét không còn hiệu lực.
    pub fn clear(&mut self) {
        self.selected.clear();
        self.visible.clear();
        self.confirming = false;
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|selected| **selected).count()
    }

    /// Tổng dung lượng giải phóng được nếu chuyển đi mọi clip đang chọn (kèm file đi kèm).
    pub fn selected_mb(&self, report: &ScanReport) -> f64 {
        report
            .unused
            .iter()
            .enumerate()
            .filter(|(index, _)| self.is_selected(*index))
            .map(|(_, clip)| clip.total_mb())
            .sum()
    }

    /// Tính lại danh sách clip hiển thị theo chữ tìm kiếm và nhóm lọc.
    pub fn refresh(&mut self, report: &ScanReport) {
        let query = self.query.trim().to_lowercase();
        let filter = self.filter;

        let visible: Vec<usize> = report
            .unused
            .iter()
            .enumerate()
            .filter(|(index, clip)| {
                let selected = self.is_selected(*index);
                let in_group = match filter {
                    ReviewFilter::All => true,
                    ReviewFilter::Selected => selected,
                    ReviewFilter::Kept => !selected,
                };
                in_group
                    && (query.is_empty()
                        || clip.name.to_lowercase().contains(&query)
                        || clip.path.to_string_lossy().to_lowercase().contains(&query))
            })
            .map(|(index, _)| index)
            .collect();

        self.visible = visible;
    }
}

/// Một file cần chuyển: từ đâu đến đâu.
#[derive(Clone, Debug)]
pub struct MoveItem {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Việc di chuyển một clip cùng các file đi kèm của nó.
#[derive(Clone, Debug)]
pub struct MoveJob {
    /// Chỉ số của clip trong `ScanReport.unused`.
    pub index: usize,
    pub name: String,
    /// Clip chính đứng đầu, theo sau là các file đi kèm (cùng đi vào một thư mục đích).
    pub items: Vec<MoveItem>,
    pub size_mb: f64,
    /// Thư mục `_ChuaSuDung` đích, nằm trong thư mục rà soát sở hữu clip.
    pub holding: PathBuf,
}

/// Một thư mục `_ChuaSuDung` đã nhận file, kèm số clip đã chuyển vào đó.
#[derive(Clone, Debug)]
pub struct HoldingDir {
    pub path: PathBuf,
    pub moved: usize,
}

/// Tiến trình của một lần di chuyển đang chạy.
#[derive(Clone, Debug)]
pub struct MoveProgress {
    pub queue: VecDeque<MoveJob>,
    pub total: usize,
    pub done: usize,
    /// Số clip đã chuyển thành công.
    pub moved: usize,
    /// Số file đã chuyển thành công (clip cộng file đi kèm).
    pub moved_files: usize,
    pub failed: usize,
    pub moved_mb: f64,
    /// Chỉ số (trong `ScanReport.unused`) của các clip đã chuyển xong.
    pub moved_indices: Vec<usize>,
    pub holding: Vec<HoldingDir>,
    pub log: Vec<LogLine>,
    /// Người dùng bấm Hủy: dừng sau khi clip đang chuyển xong.
    pub cancel_requested: bool,
}

impl MoveProgress {
    pub fn new(jobs: VecDeque<MoveJob>) -> Self {
        Self {
            total: jobs.len(),
            queue: jobs,
            done: 0,
            moved: 0,
            moved_files: 0,
            failed: 0,
            moved_mb: 0.0,
            moved_indices: Vec::new(),
            holding: Vec::new(),
            log: Vec::new(),
            cancel_requested: false,
        }
    }

    /// Ghi nhận một clip đã chuyển xong.
    pub fn note_moved(&mut self, job: &MoveJob) {
        self.moved += 1;
        self.moved_files += job.items.len();
        self.moved_mb += job.size_mb;
        self.moved_indices.push(job.index);

        if let Some(position) = self.holding.iter().position(|dir| dir.path == job.holding) {
            self.holding[position].moved += 1;
        } else {
            self.holding.push(HoldingDir {
                path: job.holding.clone(),
                moved: 1,
            });
        }
    }

    pub fn into_report(self, cancelled: bool) -> MoveReport {
        MoveReport {
            total: self.total,
            moved: self.moved,
            moved_files: self.moved_files,
            failed: self.failed,
            moved_mb: self.moved_mb,
            holding: self.holding,
            log: self.log,
            cancelled,
        }
    }
}

/// Kết quả một lần di chuyển đã kết thúc (hoặc bị hủy giữa chừng).
#[derive(Clone, Debug)]
pub struct MoveReport {
    pub total: usize,
    pub moved: usize,
    pub moved_files: usize,
    pub failed: usize,
    pub moved_mb: f64,
    pub holding: Vec<HoldingDir>,
    pub log: Vec<LogLine>,
    pub cancelled: bool,
}

#[derive(Clone, Debug, Default)]
pub enum MoveRun {
    #[default]
    Idle,
    Running(MoveProgress),
    Finished(MoveReport),
}

impl MoveRun {
    pub fn is_running(&self) -> bool {
        matches!(self, MoveRun::Running(_))
    }
}

// ---------------------------------------------------------------------------
// Thông báo nổi (toast)
// ---------------------------------------------------------------------------

/// Số nhịp (mỗi nhịp 250 ms) một thông báo nổi tồn tại trước khi tự biến mất: khoảng 6 giây.
pub const TOAST_TICKS: u32 = 24;

/// Số thông báo nổi tối đa hiện cùng lúc; thông báo cũ nhất bị đẩy đi khi có thêm.
pub const MAX_TOASTS: usize = 3;

/// Thông báo nổi cho các sự kiện quan trọng (xong chuyển đổi, xong quét, xong di chuyển...).
#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub tone: Tone,
    pub text: String,
    pub ticks_left: u32,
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
    pub cleanup_view: CleanupView,
    pub folders: Vec<ScanFolder>,
    pub scan: ScanRun,
    pub review: ReviewState,
    pub move_run: MoveRun,
    /// Kế hoạch xuất .llc đã tính sẵn (làm mới khi timeline hoặc cấu hình đổi).
    pub plan: PlanSet,
    /// Chỉ số (trong `plan.items`) của các clip đang hiển thị ở góc nhìn Xem trước.
    pub preview_visible: Vec<usize>,
    pub toasts: Vec<Toast>,
    pub status: StatusMessage,
    /// `true` khi đang chạy backend giả lập (hiện nhãn "Giả lập").
    pub mock_mode: bool,
    /// Các timeline đang chờ đọc xong.
    pub import_batch: ImportBatch,
    next_scan: u64,
    next_id: u64,
    next_folder: u64,
    next_toast: u64,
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
            cleanup_view: CleanupView::Folders,
            folders: Vec::new(),
            scan: ScanRun::Idle,
            review: ReviewState::default(),
            move_run: MoveRun::Idle,
            plan: PlanSet::default(),
            preview_visible: Vec::new(),
            toasts: Vec::new(),
            status: StatusMessage::new(Tone::Info, "Sẵn sàng. Hãy nạp file timeline để bắt đầu."),
            mock_mode,
            import_batch: ImportBatch::default(),
            next_scan: 0,
            next_id: 0,
            next_folder: 0,
            next_toast: 0,
        }
    }

    pub fn next_timeline_id(&mut self) -> TimelineId {
        self.next_id += 1;
        TimelineId(self.next_id)
    }

    /// Thêm một thông báo nổi; khi đã đủ `MAX_TOASTS` thì bỏ thông báo cũ nhất.
    pub fn push_toast(&mut self, tone: Tone, text: impl Into<String>) {
        self.next_toast += 1;
        self.toasts.push(Toast {
            id: self.next_toast,
            tone,
            text: text.into(),
            ticks_left: TOAST_TICKS,
        });
        while self.toasts.len() > MAX_TOASTS {
            self.toasts.remove(0);
        }
    }

    pub fn next_scan_id(&mut self) -> u64 {
        self.next_scan += 1;
        self.next_scan
    }

    /// Còn timeline đang đọc ở luồng nền.
    pub fn is_reading(&self) -> bool {
        self.timelines
            .iter()
            .any(|entry| entry.status == TimelineStatus::Reading)
    }

    pub fn next_folder_id(&mut self) -> FolderId {
        self.next_folder += 1;
        FolderId(self.next_folder)
    }

    pub fn has_folder(&self, path: &Path) -> bool {
        let wanted = paths::normalize(path);
        self.folders
            .iter()
            .any(|folder| paths::normalize(&folder.path) == wanted)
    }

    pub fn has_path(&self, path: &Path) -> bool {
        self.timelines.iter().any(|entry| entry.path.as_path() == path)
    }

    pub fn summary(&self) -> SourceSummary {
        let mut summary = SourceSummary {
            total: self.timelines.len(),
            ..SourceSummary::default()
        };

        // `clips` đếm file media DUY NHẤT: cùng một file dùng ở nhiều timeline chỉ tính một lần.
        let mut unique: HashSet<String> = HashSet::new();
        for entry in &self.timelines {
            match &entry.status {
                TimelineStatus::Valid { .. } => {
                    summary.valid += 1;
                    for clip in &entry.clips {
                        unique.insert(paths::normalize(&clip.source));
                    }
                }
                TimelineStatus::Warning { .. } => summary.warnings += 1,
                TimelineStatus::Reading => {}
            }
        }
        summary.clips = unique.len() as u32;

        summary
    }
}
