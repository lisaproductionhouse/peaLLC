//! THÀNH PHẦN GIAO DIỆN.
//!
//! Quy ước:
//! - Mỗi khối là một hàm `render(state, palette, cx)` trả về phần tử; chỉ ĐỌC `AppState`.
//! - Tương tác không sửa state: dùng `send(cx, UiEvent::...)` (sự kiện cố định) hoặc
//!   `emit(cx, |giá_trị| UiEvent::...)` (sự kiện phụ thuộc giá trị, ví dụ trạng thái mới của
//!   một công tắc) để phát sự kiện.
//! - Mảnh nhỏ dùng lại nằm ở `widgets`; icon ở `icons`.

pub mod cleanup;
pub mod convert;
pub mod icons;
pub mod page_bar;
pub mod source_panel;
pub mod toasts;
pub mod widgets;
pub mod workspace;

use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::Page;
use icons::Glyph;

/// Icon đại diện cho mỗi trang.
pub fn page_glyph(page: Page) -> Glyph {
    match page {
        Page::Convert => Glyph::Scissors,
        Page::Cleanup => Glyph::Archive,
    }
}

/// Tạo bộ lắng nghe phát một `UiEvent` khi phần tử nhận sự kiện kiểu `E`; `make` đổi giá trị
/// của sự kiện UI thành `UiEvent` (ví dụ `&bool` mới của `Switch`).
///
/// Về lỗi E0700: KHÔNG trả về thẳng `cx.listener(...)` từ một hàm dùng chung. Kiểu `impl Fn`
/// mà GPUI trả về ghi nhận (capture) vòng đời ẩn danh của `Context`, còn kiểu trả về của hàm
/// bạn tự viết thì không, nên trình biên dịch báo E0700. Ở đây ta chỉ giữ một `WeakEntity`
/// (không có vòng đời) trong closure nên không còn vấn đề đó.
pub fn emit<E: 'static>(
    cx: &Context<AppRoot>,
    make: impl Fn(&E) -> UiEvent + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let this = cx.weak_entity();
    move |value: &E, _window: &mut Window, cx: &mut App| {
        let event = make(value);
        this.update(cx, |root, cx| root.dispatch(event, cx)).ok();
    }
}

/// Như `emit` nhưng cho sự kiện cố định, không phụ thuộc giá trị (ví dụ `.on_click(...)`).
pub fn send<E: 'static>(
    cx: &Context<AppRoot>,
    event: UiEvent,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    emit(cx, move |_: &E| event.clone())
}
