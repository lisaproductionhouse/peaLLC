//! GÓC NHÌN "THƯ MỤC" của trang Dọn dẹp clip.
//!
//! Hai khối:
//! - "Thư mục cần rà soát": một hoặc nhiều thư mục chứa footage gốc, thêm/bỏ từng thư mục, kèm
//!   cảnh báo khi các thư mục lồng nhau (cha - con).
//! - "Kết quả quét": tiến trình khi đang quét và tóm tắt khi quét xong (số file, đã dùng,
//!   chưa dùng, dung lượng giải phóng được), kèm cảnh báo nổi bật nếu tỷ lệ chưa dùng quá cao.
//!
//! Thêm thư mục bằng nút "Thêm thư mục…" hoặc thả thư mục vào cửa sổ (xem `Controller::handle_drop`).

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::cleanup::{self, UNUSED_WARN_RATIO};
use crate::events::UiEvent;
use crate::plan::format_size;
use crate::state::{AppState, FolderId, ScanFolder, ScanProgress, ScanReport, ScanRun};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap(px(8.))
        .child(folders_card(state, p, cx))
        .child(scan_card(state, p))
}

// ---------------------------------------------------------------------------
// Khối 1: thư mục cần rà soát
// ---------------------------------------------------------------------------

fn folders_card(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let scanning = state.scan.is_running();
    let count = state.folders.len();
    let nested = cleanup::nested_ids(&state.folders);
    let pairs = cleanup::nested_pairs(&state.folders);

    let right = h_flex()
        .gap(px(6.))
        .child(widgets::info_tip(
            "folders-info",
            "Ứng dụng không xóa file. Clip chưa dùng sẽ được chuyển vào thư mục _ChuaSuDung ngay trong thư mục gốc tương ứng, giữ nguyên cấu trúc thư mục con.",
        ))
        .child(
            Button::new("clear-scan-folders")
                .ghost()
                .xsmall()
                .label("Xóa hết")
                .disabled(scanning || count == 0)
                .on_click(send::<ClickEvent>(cx, UiEvent::ClearScanFolders)),
        )
        .child(
            Button::new("add-scan-folder")
                .outline()
                .small()
                .icon(icon(Glyph::Plus))
                .label("Thêm thư mục…")
                .disabled(scanning)
                .on_click(send::<ClickEvent>(cx, UiEvent::PickScanFolder)),
        );

    let rows: Vec<AnyElement> = state
        .folders
        .iter()
        .enumerate()
        .map(|(index, folder)| {
            let last = index + 1 == count;
            folder_row(
                index,
                folder,
                last,
                nested.contains(&folder.id),
                scanning,
                p,
                cx,
            )
            .into_any_element()
        })
        .collect();

    let body: AnyElement = if rows.is_empty() {
        empty_folders(p).into_any_element()
    } else {
        v_flex().w_full().children(rows).into_any_element()
    };

    let warning = (!pairs.is_empty()).then(|| nested_warning(&state.folders, &pairs, p));

    widgets::panel(p, Glyph::FolderOpen, "Thư mục cần rà soát", right)
        .child(body)
        .when_some(warning, |this, banner| this.child(banner))
}

fn folder_row(
    index: usize,
    folder: &ScanFolder,
    last: bool,
    nested: bool,
    scanning: bool,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let name = short_name(&folder.path);
    let parent = folder
        .path
        .parent()
        .map(|dir| dir.display().to_string())
        .unwrap_or_default();
    let status = match folder.last_files {
        Some(files) => format!("{files} file"),
        None => "Chưa quét".to_string(),
    };
    let hover_bg = p.hover;

    h_flex()
        .id(("scan-folder", index))
        .w_full()
        .gap(px(10.))
        .px(px(14.))
        .py(px(8.))
        .when(!last, |this| this.border_b_1().border_color(p.border))
        .hover(move |style| style.bg(hover_bg))
        .child(
            h_flex()
                .flex_none()
                .size(px(30.))
                .justify_center()
                .rounded(px(8.))
                .bg(p.accent_wash)
                .child(icon(Glyph::FolderOpen).size(px(15.)).text_color(p.accent)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(name),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(p.text_muted)
                        .child(parent),
                ),
        )
        .when(nested, |this| {
            this.child(widgets::badge("Lồng nhau", p.warning, p.warning_wash))
        })
        .child(
            div()
                .flex_none()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(status),
        )
        .child(
            Button::new(("remove-scan-folder", index))
                .ghost()
                .xsmall()
                .icon(icon(Glyph::Close))
                .tooltip("Bỏ thư mục này")
                .disabled(scanning)
                .on_click(send::<ClickEvent>(
                    cx,
                    UiEvent::RemoveScanFolder(folder.id),
                )),
        )
}

fn empty_folders(p: &Palette) -> impl IntoElement {
    v_flex()
        .w_full()
        .items_center()
        .gap(px(4.))
        .px(px(24.))
        .py(px(28.))
        .child(
            icon(Glyph::FolderOpen)
                .size(px(22.))
                .text_color(p.text_muted),
        )
        .child(
            div()
                .mt(px(4.))
                .font_weight(FontWeight::MEDIUM)
                .child("Chưa có thư mục nào"),
        )
        .child(
            div()
                .text_center()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child("Thả thư mục chứa footage vào cửa sổ, hoặc bấm “Thêm thư mục…”."),
        )
}

/// Dải cảnh báo khi có thư mục chứa thư mục khác trong danh sách.
fn nested_warning(
    folders: &[ScanFolder],
    pairs: &[(FolderId, FolderId)],
    p: &Palette,
) -> Div {
    let find = |id: FolderId| folders.iter().find(|folder| folder.id == id);
    let lines: Vec<String> = pairs
        .iter()
        .take(3)
        .filter_map(|&(parent, child)| {
            let parent = find(parent)?;
            let child = find(child)?;
            Some(format!(
                "“{}” đã chứa “{}”",
                short_name(&parent.path),
                short_name(&child.path)
            ))
        })
        .collect();

    h_flex()
        .w_full()
        .items_start()
        .gap(px(8.))
        .px(px(14.))
        .py(px(10.))
        .border_t_1()
        .border_color(p.border)
        .bg(p.warning_wash)
        .child(icon(Glyph::Alert).size(px(14.)).text_color(p.warning))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.))
                .text_color(p.warning)
                .child(format!(
                    "Thư mục lồng nhau: {}. File chung chỉ được quét một lần.",
                    lines.join("; ")
                )),
        )
}

/// Tên thư mục (thành phần cuối của đường dẫn); đường dẫn gốc như `D:/` thì hiện nguyên.
fn short_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

// ---------------------------------------------------------------------------
// Khối 2: kết quả quét
// ---------------------------------------------------------------------------

fn scan_card(state: &AppState, p: &Palette) -> impl IntoElement {
    let (badge, body): (Div, AnyElement) = match &state.scan {
        ScanRun::Idle => (
            widgets::badge("Chưa quét", p.text_muted, p.raised),
            hint(
                "Thêm thư mục rồi bấm “Quét và so sánh” để đối chiếu với các timeline đã nạp.",
                p,
            )
            .into_any_element(),
        ),
        ScanRun::Running(progress) => (
            widgets::badge(
                format!("Đang quét {}/{}", progress.done, progress.total),
                p.info,
                p.info_wash,
            ),
            running_body(progress, p).into_any_element(),
        ),
        ScanRun::Finished(report) => (
            if report.cancelled {
                widgets::badge("Đã hủy", p.warning, p.warning_wash)
            } else {
                widgets::badge("Hoàn tất", p.accent, p.accent_wash)
            },
            finished_body(report, p).into_any_element(),
        ),
    };

    widgets::panel(p, Glyph::Search, "Kết quả quét", badge).child(body)
}

fn hint(text: &'static str, p: &Palette) -> impl IntoElement {
    div()
        .px(px(14.))
        .py(px(16.))
        .text_size(px(12.5))
        .text_color(p.text_muted)
        .child(text)
}

fn running_body(progress: &ScanProgress, p: &Palette) -> impl IntoElement {
    let fraction = if progress.total == 0 {
        0.0
    } else {
        progress.done as f32 / progress.total as f32
    };

    h_flex().w_full().px(px(14.)).py(px(16.)).child(widgets::progress_line(
        fraction,
        format!(
            "Đang đối chiếu {}/{} file với clip đã dùng trên timeline…",
            progress.done, progress.total
        ),
        p,
    ))
}

fn finished_body(report: &ScanReport, p: &Palette) -> impl IntoElement {
    let counts = h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(20.))
        .px(px(14.))
        .py(px(12.))
        .child(widgets::count_chip(
            p.text_faint,
            report.scanned,
            "file đã quét",
            p,
        ))
        .child(widgets::count_chip(p.accent, report.used, "đã dùng", p))
        .child(widgets::count_chip(
            if report.unused.is_empty() {
                p.text_faint
            } else {
                p.warning
            },
            report.unused.len(),
            "chưa dùng",
            p,
        ))
        .when(!report.unused.is_empty(), |this| {
            this.child(
                div()
                    .text_color(p.text_muted)
                    .child(format!("giải phóng được {}", format_size(report.unused_mb))),
            )
        });

    // Tỷ lệ "chưa dùng" quá cao thường nghĩa là còn thiếu file XML của một số timeline.
    let too_many = !report.cancelled && report.unused_ratio() > UNUSED_WARN_RATIO;
    let warning = h_flex()
        .w_full()
        .items_start()
        .gap(px(8.))
        .px(px(14.))
        .py(px(10.))
        .border_t_1()
        .border_color(p.border)
        .bg(p.warning_wash)
        .child(icon(Glyph::Alert).size(px(14.)).text_color(p.warning))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.5))
                .text_color(p.warning)
                .child(format!(
                    "Hơn một nửa số file ({:.0}%) bị đánh dấu chưa dùng. Hãy kiểm tra đã nạp đủ file XML của mọi timeline chưa trước khi dọn.",
                    report.unused_ratio() * 100.0
                )),
        );

    v_flex()
        .w_full()
        .child(counts)
        .when(too_many, |this| this.child(warning))
}
