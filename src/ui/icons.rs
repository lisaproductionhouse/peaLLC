//! Icon nhúng thẳng vào mã nguồn: SVG kiểu Lucide, nét 1.75px, đổi màu bằng `text_color`.
//! Dùng `Icon::data` của GPUI Kit nên không cần đăng ký thêm asset nào.

use gpui_kit::component::Icon;

#[derive(Clone, Copy, Debug)]
pub enum Glyph {
    Upload,
    FolderOpen,
    FileCode,
    FileX,
    Close,
    Trash,
    Scissors,
    Archive,
    Layers,
    Alert,
    Clock,
    Funnel,
    Info,
    Search,
    Plus,
    Check,
}

macro_rules! lucide {
    ($($body:literal),+ $(,)?) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#,
            $($body,)+
            "</svg>"
        )
    };
}

impl Glyph {
    fn svg(self) -> &'static str {
        match self {
            Glyph::Upload => lucide!(
                r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>"#,
                r#"<polyline points="17 8 12 3 7 8"/>"#,
                r#"<line x1="12" x2="12" y1="3" y2="15"/>"#,
            ),
            Glyph::FolderOpen => lucide!(
                r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#,
            ),
            Glyph::FileCode => lucide!(
                r#"<path d="M10 12.5 8 15l2 2.5"/>"#,
                r#"<path d="m14 12.5 2 2.5-2 2.5"/>"#,
                r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7z"/>"#,
                r#"<path d="M14 2v4a2 2 0 0 0 2 2h4"/>"#,
            ),
            Glyph::FileX => lucide!(
                r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7z"/>"#,
                r#"<path d="M14 2v4a2 2 0 0 0 2 2h4"/>"#,
                r#"<path d="m14.5 12.5-5 5"/>"#,
                r#"<path d="m9.5 12.5 5 5"/>"#,
            ),
            Glyph::Close => lucide!(
                r#"<path d="M18 6 6 18"/>"#,
                r#"<path d="m6 6 12 12"/>"#,
            ),
            Glyph::Trash => lucide!(
                r#"<path d="M3 6h18"/>"#,
                r#"<path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/>"#,
                r#"<path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>"#,
                r#"<line x1="10" x2="10" y1="11" y2="17"/>"#,
                r#"<line x1="14" x2="14" y1="11" y2="17"/>"#,
            ),
            Glyph::Scissors => lucide!(
                r#"<circle cx="6" cy="6" r="3"/>"#,
                r#"<path d="M8.12 8.12 12 12"/>"#,
                r#"<path d="M20 4 8.12 15.88"/>"#,
                r#"<circle cx="6" cy="18" r="3"/>"#,
                r#"<path d="M14.8 14.8 20 20"/>"#,
            ),
            Glyph::Archive => lucide!(
                r#"<rect width="20" height="5" x="2" y="3" rx="1"/>"#,
                r#"<path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/>"#,
                r#"<path d="M10 12h4"/>"#,
            ),
            Glyph::Layers => lucide!(
                r#"<path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/>"#,
                r#"<path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/>"#,
                r#"<path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>"#,
            ),
            Glyph::Alert => lucide!(
                r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/>"#,
                r#"<path d="M12 9v4"/>"#,
                r#"<path d="M12 17h.01"/>"#,
            ),
            Glyph::Clock => lucide!(
                r#"<circle cx="12" cy="12" r="10"/>"#,
                r#"<polyline points="12 6 12 12 16 14"/>"#,
            ),
            Glyph::Funnel => lucide!(
                r#"<polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/>"#,
            ),
            Glyph::Info => lucide!(
                r#"<circle cx="12" cy="12" r="10"/>"#,
                r#"<path d="M12 16v-4"/>"#,
                r#"<path d="M12 8h.01"/>"#,
            ),
            Glyph::Search => lucide!(
                r#"<circle cx="11" cy="11" r="8"/>"#,
                r#"<path d="m21 21-4.3-4.3"/>"#,
            ),
            Glyph::Plus => lucide!(
                r#"<path d="M5 12h14"/>"#,
                r#"<path d="M12 5v14"/>"#,
            ),
            Glyph::Check => lucide!(r#"<path d="M20 6 9 17l-5-5"/>"#,),
        }
    }
}

/// Tạo `Icon`. Chỉnh cỡ bằng `.size(px(..))`, màu bằng `.text_color(..)`.
pub fn icon(glyph: Glyph) -> Icon {
    Icon::default().data(glyph.svg().as_bytes())
}
