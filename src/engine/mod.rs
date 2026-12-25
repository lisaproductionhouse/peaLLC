//! LÕI XỬ LÝ chuyển từ bản egui: đọc FCP7 XML, ghi `.llc`, duyệt thư mục và di chuyển file.
//!
//! Rust thuần, không dính GPUI. Các hàm ở đây đụng tới đĩa nên chỉ được gọi qua `RealBackend`
//! từ luồng nền (xem `effects.rs`).

pub mod llc;
pub mod models;
pub mod mover;
pub mod pathurl;
pub mod scan;
pub mod timeline;
pub mod xml_parser;
