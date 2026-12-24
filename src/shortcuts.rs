//! PHÍM TẮT TOÀN ỨNG DỤNG.
//!
//! | Phím                | Việc                                                         |
//! |---------------------|--------------------------------------------------------------|
//! | Ctrl/Cmd + 1        | trang Chuyển đổi LLC                                         |
//! | Ctrl/Cmd + 2        | trang Dọn dẹp clip                                           |
//! | Ctrl/Cmd + O        | thêm file timeline                                           |
//! | Ctrl/Cmd + Enter    | việc chính của trang (Chuyển đổi, Quét, hoặc Di chuyển file)  |
//! | Esc                 | hủy việc đang chạy, hoặc thoát bước xác nhận di chuyển        |
//!
//! Các phím gắn với hành động ở cấp ứng dụng (`App::on_action`) nên hoạt động bất kể phần tử nào
//! đang được focus. Riêng "Xác nhận di chuyển" cố ý KHÔNG có phím tắt: phải bấm chuột.

use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, Page, ScanRun};

actions!(
    peallc,
    [ShowConvertPage, ShowCleanupPage, AddTimelines, RunPrimary, CancelCurrent]
);

/// Gắn phím vào các hành động. Gọi một lần khi khởi động, sau `gpui_kit::init`.
pub fn bind_keys(cx: &mut App) {
    // "Secondary" trên macOS là Cmd, các hệ điều hành khác là Ctrl. Chuỗi phím phải là hằng viết
    // sẵn: đừng ghép bằng `format!`, chuỗi tạm bị hủy quá sớm và trình biên dịch báo lỗi E0716.
    const MAC: bool = cfg!(target_os = "macos");

    cx.bind_keys([
        KeyBinding::new(if MAC { "cmd-1" } else { "ctrl-1" }, ShowConvertPage, None),
        KeyBinding::new(if MAC { "cmd-2" } else { "ctrl-2" }, ShowCleanupPage, None),
        KeyBinding::new(if MAC { "cmd-o" } else { "ctrl-o" }, AddTimelines, None),
        KeyBinding::new(if MAC { "cmd-enter" } else { "ctrl-enter" }, RunPrimary, None),
        KeyBinding::new("escape", CancelCurrent, None),
    ]);
}

/// Nối các hành động với view gốc. Gọi khi tạo `AppRoot`.
pub fn register(cx: &mut Context<AppRoot>) {
    let weak = cx.weak_entity();
    bind::<ShowConvertPage>(&weak, cx, |_| Some(UiEvent::SelectPage(Page::Convert)));
    bind::<ShowCleanupPage>(&weak, cx, |_| Some(UiEvent::SelectPage(Page::Cleanup)));
    bind::<AddTimelines>(&weak, cx, |_| Some(UiEvent::PickTimelines));
    bind::<RunPrimary>(&weak, cx, primary_event);
    bind::<CancelCurrent>(&weak, cx, cancel_event);
}

fn bind<A: Action>(
    weak: &WeakEntity<AppRoot>,
    cx: &mut App,
    event: impl Fn(&AppState) -> Option<UiEvent> + 'static,
) {
    let weak = weak.clone();
    cx.on_action(move |_: &A, cx: &mut App| {
        weak.update(cx, |root, cx| {
            if let Some(event) = event(root.state()) {
                root.dispatch(event, cx);
            }
        })
        .ok();
    });
}

/// Việc chính của trang hiện tại, hoặc `None` nếu đang bận hay đang chờ xác nhận.
fn primary_event(state: &AppState) -> Option<UiEvent> {
    match state.page {
        Page::Convert => {
            if state.run.is_running() {
                None
            } else {
                Some(UiEvent::StartConvert)
            }
        }
        Page::Cleanup => {
            if state.scan.is_running() || state.move_run.is_running() || state.review.confirming {
                return None;
            }
            match &state.scan {
                ScanRun::Finished(report) if !report.cancelled => Some(UiEvent::RequestMove),
                _ => Some(UiEvent::StartScan),
            }
        }
    }
}

/// Việc "hủy" hợp lý nhất vào lúc này, hoặc `None` nếu không có gì để hủy.
fn cancel_event(state: &AppState) -> Option<UiEvent> {
    if state.move_run.is_running() {
        Some(UiEvent::CancelMove)
    } else if state.scan.is_running() {
        Some(UiEvent::CancelScan)
    } else if state.run.is_running() {
        Some(UiEvent::CancelConvert)
    } else if state.review.confirming {
        Some(UiEvent::CancelConfirmMove)
    } else {
        None
    }
}
