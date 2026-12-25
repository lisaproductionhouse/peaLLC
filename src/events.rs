//! SỰ KIỆN TƯƠNG TÁC: mọi thứ người dùng có thể làm, mô tả bằng dữ liệu thuần.
//!
//! Giao diện không tự sửa trạng thái. Nó chỉ phát ra một `UiEvent`; `AppRoot::dispatch`
//! chuyển sự kiện đó cho `Controller`. Thêm tính năng mới = thêm một biến thể ở đây,
//! một nhánh trong `Controller::handle`, và một nút/vùng trong giao diện.

use std::path::PathBuf;

use crate::backend::{ExportOutcome, MoveOutcome, TimelineInspection};
use crate::state::{
    CleanupView, ConvertView, ExportJob, ExtendEdge, FilterKind, FolderId, MediaFile, MoveJob,
    Page, PreviewFilter, ReviewFilter, TimelineId,
};

#[derive(Clone, Debug)]
pub enum UiEvent {
    // --- Chung ---
    /// Bấm một trang trên thanh chuyển trang.
    SelectPage(Page),

    // --- Nguồn Timeline XML (dùng chung) ---
    /// Bấm "Chọn file…" ở khung nạp Timeline XML.
    PickTimelines,
    /// Thả file vào cửa sổ (hoặc kết quả của hộp thoại chọn file).
    DropPaths(Vec<PathBuf>),
    /// Xóa một timeline khỏi danh sách.
    RemoveTimeline(TimelineId),
    /// Xóa tất cả timeline khỏi danh sách.
    ClearTimelines,
    /// Tác vụ nền đã đọc xong một file timeline.
    TimelineInspected(TimelineId, TimelineInspection),
    /// Không mở được hộp thoại chọn file của hệ điều hành.
    DialogFailed(String),

    // --- Chuyển đổi LLC: cấu hình ---
    /// Đổi khoảng an toàn (giây) ở một đầu của đoạn cắt.
    SetExtend(ExtendEdge, f64),
    /// Bật/tắt một bộ lọc loại trừ.
    SetFilterEnabled(FilterKind, bool),
    /// Đổi giá trị của một bộ lọc (MB, %, số phân đoạn).
    SetFilterValue(FilterKind, f64),
    /// Tắt cả bốn bộ lọc.
    DisableAllFilters,
    /// Bật/tắt lưu file .llc cạnh file media gốc.
    SetSaveNextToSource(bool),
    /// Bấm "Chọn thư mục…" cho thư mục xuất dự phòng / chung.
    PickOutputDir,
    /// Đặt (hoặc bỏ, với `None`) thư mục xuất dự phòng / chung.
    SetOutputDir(Option<PathBuf>),

    // --- Chuyển đổi LLC: xem trước và chạy ---
    /// Chuyển giữa các góc nhìn Cấu hình / Xem trước / Kết quả.
    SetConvertView(ConvertView),
    /// Đổi nhóm clip hiển thị ở góc nhìn Xem trước.
    SetPreviewFilter(PreviewFilter),
    /// Bấm "Chuyển đổi".
    StartConvert,
    /// Tác vụ nền đã ghi xong (hoặc lỗi) một file .llc.
    LlcExported(ExportJob, ExportOutcome),
    /// Bấm "Hủy" khi đang chuyển đổi.
    CancelConvert,
    /// Bấm "Mở thư mục" ở kết quả.
    OpenOutputDir(PathBuf),

    // --- Dọn dẹp clip ---
    /// Chuyển giữa các góc nhìn Thư mục / Clip thừa / Kết quả.
    SetCleanupView(CleanupView),
    /// Bấm "Thêm thư mục…" ở danh sách thư mục rà soát.
    PickScanFolder,
    /// Thêm thư mục rà soát (kết quả hộp thoại, hoặc thả thư mục vào cửa sổ).
    AddScanFolders(Vec<PathBuf>),
    /// Bỏ một thư mục khỏi danh sách rà soát.
    RemoveScanFolder(FolderId),
    /// Bỏ tất cả thư mục khỏi danh sách rà soát.
    ClearScanFolders,
    /// Bấm "Quét và so sánh".
    StartScan,
    /// Tác vụ nền đã liệt kê xong một thư mục của lần quét `scan`.
    FolderListed {
        scan: u64,
        folder: FolderId,
        files: Vec<MediaFile>,
    },
    /// Bấm "Hủy" khi đang quét.
    CancelScan,

    // --- Dọn dẹp clip: chọn lọc và di chuyển ---
    /// Đổi chữ tìm kiếm trong danh sách clip thừa.
    SetReviewQuery(String),
    /// Đổi nhóm clip hiển thị (tất cả / sẽ chuyển / giữ lại).
    SetReviewFilter(ReviewFilter),
    /// Chọn hoặc bỏ chọn một clip; file đi kèm của nó đi theo.
    ToggleUnused(usize, bool),
    /// Chọn tất cả hoặc bỏ chọn tất cả các clip đang hiển thị.
    SelectVisible(bool),
    /// Bấm "Di chuyển file": chuyển sang bước xác nhận cuối cùng.
    RequestMove,
    /// Bấm "Quay lại" ở bước xác nhận.
    CancelConfirmMove,
    /// Bấm "Xác nhận di chuyển".
    ConfirmMove,
    /// Tác vụ nền đã chuyển xong (hoặc lỗi) một clip.
    ClipMoved(MoveJob, MoveOutcome),
    /// Bấm "Hủy" khi đang di chuyển.
    CancelMove,
    /// Bấm "Mở" ở một thư mục `_ChuaSuDung` trong kết quả.
    OpenHoldingDir(PathBuf),

    // --- Thông báo nổi ---
    /// Đóng một thông báo nổi.
    DismissToast(u64),
    /// Nhịp của bộ đếm thời gian: các thông báo nổi tự biến mất sau một lúc.
    ToastTick,
}
