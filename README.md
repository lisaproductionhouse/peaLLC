# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn.

**Trạng thái: Chặng 1 (khung ứng dụng và khu vực nạp Timeline XML).** Toàn bộ dữ liệu
đang là giả lập (`MOCK`), chưa có logic thật.

## Chạy thử

```bash
cargo run
```

Lần build đầu mất vài phút vì phải biên dịch GPUI. Cần Rust stable mới nhất
(`rustup update`) và công cụ build của hệ điều hành:

- Windows: Visual Studio Build Tools (workload "Desktop development with C++") và Windows SDK.
- macOS: Xcode bản đầy đủ (GPUI cần trình biên dịch Metal).
- Linux: các thư viện hệ thống mà GPUI yêu cầu (xem phần cài đặt trong tài liệu GPUI Kit).

`gpui-kit` được ghim đúng `=0.13.0` trong `Cargo.toml`. Thư viện này chưa 1.0 nên mỗi
bản 0.x có thể đổi API; chỉ nâng phiên bản khi sẵn sàng sửa code theo.

Thử ngay: kéo vài file bất kỳ vào cửa sổ (file `.xml`, `.fcpxml`, `.drp` hợp lệ; file khác
sẽ hiện cảnh báo), bấm "Chọn file…" (thêm file mẫu giả lập), xóa từng file hoặc xóa tất cả,
rồi chuyển qua lại hai trang ở thanh dưới cùng.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, cửa sổ
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, ghép bố cục
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend (thuần Rust)
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  └─ mock.rs       MockBackend      ← xóa khi có backend thật
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: nội dung theo trang
   ├─ page_bar.rs       thanh chuyển trang + trạng thái (đáy cửa sổ)
   ├─ widgets.rs        mảnh nhỏ dùng lại (logo, badge, thẻ...)
   └─ icons.rs          icon SVG nhúng sẵn
```

Luồng dữ liệu một chiều:

```text
thao tác ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ Backend (trait)
                                                                └▶ AppState
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

## Điểm ghép backend

Tìm nhanh bằng `grep -rnE "BACKEND|OS-HOOK|MOCK|STAGE" src`.

| Nhãn      | Ở đâu                                    | Việc cần làm                                                        |
|-----------|-------------------------------------------|---------------------------------------------------------------------|
| `BACKEND` | `backend/mod.rs`, `Backend::inspect_timeline` | Đọc file FCP7 XML / FCPXML / DRP, trả `TimelineInspection`        |
| `BACKEND` | `app.rs`, `AppRoot::new`                  | Đổi `MockBackend` thành backend thật (một dòng)                     |
| `BACKEND` | `controller.rs`, `add_timelines`          | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng            |
| `OS-HOOK` | `app.rs`, `dispatch(PickTimelines)`       | Thay file mẫu bằng hộp thoại chọn file của hệ điều hành            |
| `MOCK`    | `backend/mock.rs`                         | Xóa khi đã có backend thật                                          |
| `STAGE`   | `ui/workspace.rs`, `upcoming_card`        | Thay bằng giao diện thật của Chặng 2-5                              |

## Lộ trình

1. **Nền tảng và nguồn Timeline XML** (đã xong): khung ứng dụng, theme, nạp/xóa timeline, dữ liệu gộp.
2. **Chuyển đổi LLC, phần cấu hình**: khoảng an toàn (ô nhập số), 4 bộ lọc loại trừ và huy hiệu số bộ lọc đang bật, nơi lưu file `.llc`.
3. **Chuyển đổi LLC, xem trước và kết quả**: danh sách xem trước từng clip, xuất hàng loạt có tiến trình, nhật ký, nút mở thư mục.
4. **Dọn dẹp clip, chọn thư mục và quét**: danh sách thư mục rà soát, quét đối chiếu có tiến trình.
5. **Dọn dẹp clip, xem trước và khu vực chờ xóa**: chọn/bỏ chọn từng file, dung lượng giải phóng, chuyển vào khu vực chờ xóa, khôi phục.
6. **Hoàn thiện**: thông báo, hộp thoại xác nhận, phím tắt, trạng thái lỗi/trống, nối backend thật.
