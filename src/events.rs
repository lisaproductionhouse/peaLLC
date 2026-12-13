//! SỰ KIỆN TƯƠNG TÁC: mọi thứ người dùng có thể làm, mô tả bằng dữ liệu thuần.
//!
//! Giao diện không tự sửa trạng thái. Nó chỉ phát ra một `UiEvent`; `AppRoot::dispatch`
//! chuyển sự kiện đó cho `Controller`. Thêm tính năng mới = thêm một biến thể ở đây,
//! một nhánh trong `Controller::handle`, và một nút/vùng trong giao diện.

use std::path::PathBuf;

use crate::state::{ExtendEdge, FilterKind, Page, TimelineId};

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

    // --- Chuyển đổi LLC: cấu hình (Chặng 2) ---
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
}
