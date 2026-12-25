//! GÓC NHÌN "CLIP THỪA" của trang Dọn dẹp clip: xem trước và chọn lọc.
//!
//! Đây là nơi người dùng rà soát nên nó chiếm toàn bộ chiều cao còn lại của trang. Danh sách là
//! danh sách ẢO HÓA (`uniform_list`): chỉ vẽ những dòng đang nhìn thấy nên mượt kể cả khi có hàng
//! nghìn clip.
//!
//! - Mỗi dòng là một clip kèm tên, thư mục chứa, số file đi kèm (sidecar) và tổng dung lượng.
//!   File đi kèm đi theo clip chính: bỏ chọn clip thì file đi kèm của nó cũng được giữ lại.
//! - Tìm kiếm theo tên hoặc đường dẫn, lọc nhanh (tất cả / sẽ chuyển / giữ lại), chọn hoặc bỏ chọn
//!   tất cả các clip đang hiển thị.
//! - Cảnh báo nổi bật nếu tỷ lệ "chưa dùng" quá cao.

use std::ops::Range;
use std::path::{Component, Path};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex, Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::cleanup::UNUSED_WARN_RATIO;
use crate::events::UiEvent;
use crate::plan::format_size;
use crate::state::{AppState, MoveRun, ReviewFilter, ScanRun, UnusedClip};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

/// Chiều cao cố định của mỗi dòng (danh sách ảo hóa cần các dòng cao bằng nhau).
const ROW_HEIGHT: f32 = 34.0;
const COL_CHECK: f32 = 16.0;
const COL_FOLDER: f32 = 130.0;
const COL_SIDECAR: f32 = 84.0;
const COL_SIZE: f32 = 72.0;

// ---------------------------------------------------------------------------
// Ô tìm kiếm
// ---------------------------------------------------------------------------

/// Ô nhập của góc nhìn Clip thừa; tạo một lần khi khởi động ứng dụng.
pub struct CleanupInputs {
    search: Entity<InputState>,
}

impl CleanupInputs {
    /// Tạo ô tìm kiếm và đăng ký lắng nghe. Hãy giữ `Vec<Subscription>` trả về.
    pub fn new(window: &mut Window, cx: &mut Context<AppRoot>) -> (Self, Vec<Subscription>) {
        let search = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Tìm theo tên file hoặc thư mục…")
        });

        let subscription = cx.subscribe_in(
            &search,
            window,
            move |this: &mut AppRoot, input, event: &InputEvent, _window, cx| {
                if let InputEvent::Change = event {
                    let text = input.read(cx).value().to_string();
                    this.dispatch(UiEvent::SetReviewQuery(text), cx);
                }
            },
        );

        (Self { search }, vec![subscription])
    }
}

// ---------------------------------------------------------------------------
// Góc nhìn
// ---------------------------------------------------------------------------

/// Có danh sách clip để hiển thị không (đã quét xong và còn clip chưa dùng)?
pub fn has_list(state: &AppState) -> bool {
    matches!(&state.scan, ScanRun::Finished(report) if !report.unused.is_empty())
}

pub fn render(
    state: &AppState,
    inputs: &CleanupInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> AnyElement {
    let ScanRun::Finished(report) = &state.scan else {
        return notice(
            "Chưa có kết quả quét",
            "Hãy thêm thư mục và bấm “Quét và so sánh” ở tab Thư mục. Các clip chưa dùng sẽ hiện ở đây để bạn chọn lọc.",
            p,
        )
        .into_any_element();
    };

    if report.unused.is_empty() {
        // Danh sách trống có thể do đã chuyển hết vào `_ChuaSuDung`, hoặc do vốn không có clip thừa.
        let moved_some = matches!(&state.move_run, MoveRun::Finished(done) if done.moved > 0);
        let (title, text) = if report.cancelled {
            (
                "Chưa có kết quả đầy đủ",
                "Lần quét đã bị hủy nên chưa có kết quả đầy đủ. Hãy quét lại.",
            )
        } else if moved_some {
            (
                "Đã dọn xong",
                "Các clip được chọn đã được chuyển vào thư mục _ChuaSuDung, không còn clip nào chờ xử lý.",
            )
        } else {
            (
                "Không có clip nào chưa dùng",
                "Mọi file trong các thư mục đã quét đều được dùng trên timeline, không cần dọn gì cả.",
            )
        };
        return notice(title, text, p).into_any_element();
    }

    let review = &state.review;
    let total = report.unused.len();
    let selected_count = review.selected_count();
    let visible_count = review.visible.len();
    let busy = state.move_run.is_running();
    let too_many = !report.cancelled && report.unused_ratio() > UNUSED_WARN_RATIO;

    let chips: Vec<AnyElement> = ReviewFilter::ALL
        .iter()
        .map(|&kind| {
            let count = match kind {
                ReviewFilter::All => total,
                ReviewFilter::Selected => selected_count,
                ReviewFilter::Kept => total - selected_count,
            };
            widgets::chip(
                kind.element_id(),
                kind.label(),
                count,
                review.filter == kind,
                p,
                send::<ClickEvent>(cx, UiEvent::SetReviewFilter(kind)),
            )
            .into_any_element()
        })
        .collect();

    let toolbar = h_flex()
        .w_full()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(&inputs.search).small()),
        )
        .child(h_flex().flex_none().gap(px(6.)).children(chips));

    let banner = h_flex()
        .w_full()
        .items_start()
        .gap(px(8.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(8.))
        .bg(p.warning_wash)
        .child(icon(Glyph::Alert).size(px(14.)).text_color(p.warning))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.))
                .text_color(p.warning)
                .child(format!(
                    "Hơn một nửa số file media ({:.0}%) bị đánh dấu chưa dùng. Hãy kiểm tra đã nạp đủ file XML của mọi timeline chưa trước khi dọn.",
                    report.unused_ratio() * 100.0
                )),
        );

    let list: AnyElement = if visible_count == 0 {
        div()
            .flex_1()
            .w_full()
            .px(px(14.))
            .py(px(24.))
            .text_center()
            .text_size(px(12.5))
            .text_color(p.text_muted)
            .child("Không có clip nào khớp với tìm kiếm hoặc nhóm lọc hiện tại.")
            .into_any_element()
    } else {
        uniform_list(
            "review-list",
            visible_count,
            cx.processor(|this, range, _window, cx| rows(this.state(), range, cx)),
        )
        .flex_1()
        .min_h_0()
        .into_any_element()
    };

    let summary = {
        let mut text = format!(
            "Đã chọn {selected_count}/{total} clip, giải phóng được {}",
            format_size(review.selected_mb(report))
        );
        if visible_count != total {
            text.push_str(&format!(", đang hiển thị {visible_count}"));
        }
        text
    };

    let footer = h_flex()
        .flex_none()
        .w_full()
        .h(px(40.))
        .gap(px(6.))
        .px(px(12.))
        .border_t_1()
        .border_color(p.border)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(summary),
        )
        .child(
            Button::new("select-all")
                .ghost()
                .small()
                .label("Chọn tất cả")
                .disabled(busy || visible_count == 0)
                .on_click(send::<ClickEvent>(cx, UiEvent::SelectVisible(true))),
        )
        .child(
            Button::new("deselect-all")
                .ghost()
                .small()
                .label("Bỏ chọn tất cả")
                .disabled(busy || visible_count == 0)
                .on_click(send::<ClickEvent>(cx, UiEvent::SelectVisible(false))),
        );

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(20.))
        .pt(px(8.))
        .pb(px(10.))
        .gap(px(8.))
        .child(toolbar)
        .when(too_many, |this| this.child(banner))
        .child(
            widgets::card(p)
                .flex_1()
                .min_h_0()
                .child(header_row(p))
                .child(list)
                .child(footer),
        )
        .into_any_element()
}

/// Khung thông báo khi chưa có gì để chọn lọc. Chiếm trọn chiều cao còn lại để thanh hành động
/// luôn nằm ở đáy cửa sổ.
fn notice(title: &'static str, text: &'static str, p: &Palette) -> impl IntoElement {
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(20.))
        .pt(px(10.))
        .child(
        widgets::card(p).child(
            v_flex()
                .w_full()
                .items_center()
                .gap(px(4.))
                .px(px(24.))
                .py(px(32.))
                .child(icon(Glyph::Archive).size(px(22.)).text_color(p.text_muted))
                .child(
                    div()
                        .mt(px(4.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(
                    div()
                        .max_w(px(420.))
                        .text_center()
                        .text_size(px(12.))
                        .text_color(p.text_muted)
                        .child(text),
                ),
        ),
    )
}

fn header_row(p: &Palette) -> impl IntoElement {
    let title = |text: &'static str, width: f32| {
        div()
            .flex_none()
            .w(px(width))
            .text_size(px(11.))
            .text_color(p.text_muted)
            .child(text)
    };

    h_flex()
        .flex_none()
        .w_full()
        .h(px(28.))
        .gap(px(8.))
        .px(px(12.))
        .border_b_1()
        .border_color(p.border)
        .child(div().flex_none().w(px(COL_CHECK)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(11.))
                .text_color(p.text_muted)
                .child("Clip"),
        )
        .child(title("Thư mục", COL_FOLDER))
        .child(title("File đi kèm", COL_SIDECAR))
        .child(title("Dung lượng", COL_SIZE).text_right())
}

// ---------------------------------------------------------------------------
// Dòng của danh sách ảo hóa
// ---------------------------------------------------------------------------

/// Dựng các dòng `range` của danh sách. Hàm này chạy mỗi lần danh sách vẽ lại, chỉ cho những dòng
/// đang nhìn thấy; vì chạy sau khi `render` trả về nên nó đọc trạng thái qua `AppRoot::state`.
fn rows(state: &AppState, range: Range<usize>, cx: &mut Context<AppRoot>) -> Vec<AnyElement> {
    let p = Palette::dark();
    let ScanRun::Finished(report) = &state.scan else {
        return Vec::new();
    };
    let busy = state.move_run.is_running();

    range
        .filter_map(|row| {
            let index = *state.review.visible.get(row)?;
            let clip = report.unused.get(index)?;
            let selected = state.review.is_selected(index);
            Some(review_row(row, index, clip, selected, busy, &p, cx).into_any_element())
        })
        .collect()
}

fn review_row(
    row: usize,
    index: usize,
    clip: &UnusedClip,
    selected: bool,
    busy: bool,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let hover_bg = p.hover;
    let name_color = if selected { p.text } else { p.text_muted };

    let sidecars = if clip.sidecars.is_empty() {
        div()
    } else {
        widgets::badge(
            format!("+{} đi kèm", clip.sidecars.len()),
            p.text_muted,
            p.raised,
        )
    };

    h_flex()
        .id(("review-row", row))
        .w_full()
        .h(px(ROW_HEIGHT))
        .gap(px(8.))
        .px(px(12.))
        .border_b_1()
        .border_color(p.border)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .when(!busy, |this| {
            this.on_click(send::<ClickEvent>(
                cx,
                UiEvent::ToggleUnused(index, !selected),
            ))
        })
        .child(checkbox(selected, p))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(name_color)
                .child(clip.name.clone()),
        )
        .child(
            div()
                .flex_none()
                .w(px(COL_FOLDER))
                .truncate()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(folder_label(clip)),
        )
        .child(div().flex_none().w(px(COL_SIDECAR)).child(sidecars))
        .child(
            div()
                .flex_none()
                .w(px(COL_SIZE))
                .text_right()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(format_size(clip.total_mb())),
        )
}

/// Ô tích chọn tự vẽ: nền xanh kèm dấu tích khi được chọn.
fn checkbox(selected: bool, p: &Palette) -> Div {
    let base = h_flex()
        .flex_none()
        .size(px(COL_CHECK))
        .justify_center()
        .rounded(px(4.))
        .border_1();

    if selected {
        base.border_color(p.accent)
            .bg(p.accent)
            .child(icon(Glyph::Check).size(px(11.)).text_color(p.on_accent))
    } else {
        base.border_color(p.border_strong).bg(p.inset)
    }
}

/// Hai thành phần cuối của thư mục chứa clip, ví dụ `Cam_A/Day1`.
fn folder_label(clip: &UnusedClip) -> String {
    let parts: Vec<String> = clip
        .path
        .parent()
        .map(Path::components)
        .into_iter()
        .flatten()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    let start = parts.len().saturating_sub(2);
    parts[start..].join("/")
}
