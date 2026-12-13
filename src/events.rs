//! SỰ KIỆN TƯƠNG TÁC: mọi thứ người dùng có thể làm, mô tả bằng dữ liệu thuần.
//!
//! Giao diện không tự sửa trạng thái. Nó chỉ phát ra một `UiEvent`; `AppRoot::dispatch`
//! chuyển sự kiện đó cho `Controller`. Thêm tính năng mới = thêm một biến thể ở đây,
//! một nhánh trong `Controller::handle`, và một nút/vùng trong giao diện.

use std::path::PathBuf;

use crate::state::{Page, TimelineId};

#[derive(Clone, Debug)]
pub enum UiEvent {
    /// Bấm một trang trên thanh chuyển trang.
    SelectPage(Page),
    /// Bấm "Chọn file…" ở khung nạp Timeline XML.
    PickTimelines,
    /// Thả file vào cửa sổ (hoặc kết quả của hộp thoại chọn file).
    DropPaths(Vec<PathBuf>),
    /// Xóa một timeline khỏi danh sách.
    RemoveTimeline(TimelineId),
    /// Xóa tất cả timeline khỏi danh sách.
    ClearTimelines,
}
