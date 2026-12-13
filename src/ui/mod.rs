//! THÀNH PHẦN GIAO DIỆN.
//!
//! Quy ước:
//! - Mỗi khối là một hàm `render(state, palette, cx)` trả về phần tử; chỉ ĐỌC `AppState`.
//! - Tương tác không sửa state: dùng `send(cx, UiEvent::...)` để phát sự kiện.
//! - Mảnh nhỏ dùng lại nằm ở `widgets`; icon ở `icons`.

pub mod icons;
pub mod page_bar;
pub mod source_panel;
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

/// Tạo bộ lắng nghe phát một `UiEvent` khi phần tử nhận sự kiện `E`
/// (ví dụ `ClickEvent` cho `.on_click(...)`).
pub fn send<'a, E: 'static>(
    cx: &'a Context<'a, AppRoot>,
    event: UiEvent,
) -> impl Fn(&E, &mut Window, &mut App) + 'static + use<'a, E> {
    cx.listener(move |this, _: &E, _window, cx| {
        this.dispatch(event.clone(), cx);
    })
}
