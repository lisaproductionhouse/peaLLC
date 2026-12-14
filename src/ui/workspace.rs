//! KHÔNG GIAN LÀM VIỆC (cột phải): nội dung đổi theo trang đang chọn.
//!
//! - Trang "Chuyển đổi LLC": `ui/convert` (cấu hình, xem trước, kết quả).
//! - Trang "Dọn dẹp clip": khung báo trước `cleanup_view` (làm ở Chặng 4-5).
//!
//! STAGE: khi làm Chặng 4-5, thay `cleanup_view` bằng `ui/cleanup/`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::app::AppRoot;
use crate::state::{AppState, Page};
use crate::theme::Palette;
use crate::ui::convert::{self, ConvertInputs};
use crate::ui::icons::{icon, Glyph};
use crate::ui::{page_glyph, widgets};

pub fn render(
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    match state.page {
        Page::Convert => convert::render(state, inputs, p, cx).into_any_element(),
        Page::Cleanup => cleanup_view(state, p).into_any_element(),
    }
}

/// Tiêu đề trang: icon, tên và một dòng mô tả.
pub fn page_header(page: Page, p: &Palette) -> impl IntoElement {
    h_flex()
        .gap(px(12.))
        .child(
            h_flex()
                .flex_none()
                .size(px(36.))
                .justify_center()
                .rounded(px(10.))
                .bg(p.accent_wash)
                .child(icon(page_glyph(page)).size(px(18.)).text_color(p.accent)),
        )
        .child(
            v_flex()
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(page.title()),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_muted)
                        .child(page.description()),
                ),
        )
}

/// Một dòng tóm tắt dữ liệu từ MỌI timeline đã nạp ("gộp dữ liệu thông minh"):
/// icon, số timeline và clip hợp lệ, và nhãn trạng thái.
pub fn source_chip(state: &AppState, p: &Palette) -> Div {
    let summary = state.summary();

    let text = if summary.total == 0 {
        "Chưa có timeline nào".to_string()
    } else {
        let mut text = format!("{} timeline hợp lệ, {} clip", summary.valid, summary.clips);
        if summary.warnings > 0 {
            text.push_str(&format!(", {} cảnh báo", summary.warnings));
        }
        text
    };

    let (badge_text, badge_fg, badge_bg) = if summary.valid == 0 {
        ("Chưa có dữ liệu", p.text_muted, p.raised)
    } else if summary.warnings > 0 {
        ("Có cảnh báo", p.warning, p.warning_wash)
    } else {
        ("Sẵn sàng", p.accent, p.accent_wash)
    };

    h_flex()
        .min_w_0()
        .gap(px(8.))
        .child(icon(Glyph::Layers).size(px(15.)).text_color(p.text_muted))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .text_color(p.text_muted)
                .child(text),
        )
        .child(widgets::badge(badge_text, badge_fg, badge_bg))
}

// ---------------------------------------------------------------------------
// STAGE: trang Dọn dẹp clip, khung báo trước của Chặng 4-5. XÓA khi làm xong chặng đó.
// ---------------------------------------------------------------------------

struct Upcoming {
    title: &'static str,
    detail: &'static str,
}

static CLEANUP_PLAN: [Upcoming; 4] = [
    Upcoming {
        title: "Thư mục cần rà soát",
        detail: "Thêm một hoặc nhiều thư mục chứa footage gốc, cảnh báo nếu trùng thư mục cha và con.",
    },
    Upcoming {
        title: "Quét và so sánh",
        detail: "Đối chiếu mọi file trong các thư mục đó với clip đã dùng trong các timeline đã nạp.",
    },
    Upcoming {
        title: "Xem trước và chọn lọc",
        detail: "Danh sách clip thừa kèm file đi kèm (sidecar), chọn hoặc bỏ chọn, tìm nhanh.",
    },
    Upcoming {
        title: "Di chuyển an toàn",
        detail: "Chuyển file vào thư mục _ChuaSuDung, không bao giờ xóa vĩnh viễn tự động.",
    },
];

fn cleanup_view(state: &AppState, p: &Palette) -> impl IntoElement {
    let header = h_flex()
        .w_full()
        .gap(px(10.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.border)
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Sắp có trên trang này"),
        )
        .child(widgets::badge("Chặng 4 và 5", p.info, p.info_wash));

    let last = CLEANUP_PLAN.len() - 1;
    let rows = CLEANUP_PLAN.iter().enumerate().map(|(index, item)| {
        let row = h_flex()
            .w_full()
            .items_start()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .child(
                div()
                    .flex_none()
                    .mt(px(4.))
                    .size(px(9.))
                    .rounded_full()
                    .border_1()
                    .border_color(p.border_strong),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(item.title),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(item.detail),
                    ),
            );

        if index == last {
            row
        } else {
            row.border_b_1().border_color(p.border)
        }
    });

    v_flex()
        .id("workspace")
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(p.bg)
        .overflow_y_scroll()
        .child(
            v_flex()
                .w_full()
                .max_w(px(780.))
                .px(px(24.))
                .py(px(12.))
                .gap(px(10.))
                .child(page_header(Page::Cleanup, p))
                .child(
                    h_flex()
                        .w_full()
                        .px(px(14.))
                        .py(px(8.))
                        .bg(p.panel)
                        .border_1()
                        .border_color(p.border)
                        .rounded(px(10.))
                        .child(source_chip(state, p).flex_1()),
                )
                .child(widgets::card(p).child(header).children(rows)),
        )
}
