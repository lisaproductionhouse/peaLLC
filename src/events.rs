//! SỰ KIỆN TƯƠNG TÁC: mọi thứ người dùng có thể làm, mô tả bằng dữ liệu thuần.
//!
//! Giao diện không tự sửa trạng thái. Nó chỉ phát ra một `UiEvent`; `AppRoot::dispatch`
//! chuyển sự kiện đó cho `Controller`. Thêm tính năng mới = thêm một biến thể ở đây,
//! một nhánh trong `Controller::handle`, và một nút/vùng trong giao diện.

use std::path::PathBuf;

use crate::state::{
    CleanupView, ConvertView, ExtendEdge, FilterKind, FolderId, Page, PreviewFilter, TimelineId,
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
    /// Nhịp của bộ đếm thời gian: xử lý tiếp một file. Bản thật thay bằng báo cáo từ tác vụ nền.
    ConvertTick,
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
    /// Nhịp của bộ đếm thời gian: đối chiếu tiếp một đợt file. Bản thật thay bằng báo cáo từ tác vụ nền.
    ScanTick,
    /// Bấm "Hủy" khi đang quét.
    CancelScan,
}
