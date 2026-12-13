# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn.

**Trạng thái: Chặng 2** (khung ứng dụng, nạp Timeline XML, cấu hình chuyển đổi LLC).
Toàn bộ dữ liệu đang là giả lập (`MOCK`), chưa có logic thật.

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

Cửa sổ mặc định 960x640 (nhỏ nhất 900x600); bố cục được căn để vừa vặn với kích thước này.

Thử ngay:

- Kéo vài file vào cửa sổ (`.xml`, `.fcpxml`, `.drp` hợp lệ; file khác hiện cảnh báo), hoặc bấm
  "Chọn file…" (thêm file mẫu giả lập).
- Ở trang "Chuyển đổi LLC": gõ số vào ô khoảng an toàn (nhận cả dấu phẩy "0,5"), bật vài bộ lọc
  và xem số bộ lọc hiện ở thẻ, ở thanh trang (huy hiệu phễu) và ở dòng trạng thái; tắt "Lưu cạnh
  file media gốc" mà chưa chọn thư mục để thấy cảnh báo.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, cửa sổ 960x640
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, ghép bố cục
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend (thuần Rust)
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  └─ mock.rs       MockBackend + hộp thoại giả lập  ← xóa khi có backend thật
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ mod.rs            `send` / `emit`: phát UiEvent từ giao diện
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: tiêu đề, dải nguồn dữ liệu, định tuyến theo trang
   ├─ convert_page.rs   trang Chuyển đổi LLC: khoảng an toàn, 4 bộ lọc, nơi lưu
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

Ô nhập số: `ConvertInputs` giữ các `InputState` của GPUI Kit (bộ đệm soạn thảo, chỉ thuộc về
giao diện). Gõ xong thì `watch` đổi chữ thành số và phát `UiEvent::SetExtend` hoặc
`UiEvent::SetFilterValue`; giá trị chuẩn nằm ở `AppState.convert`.

## Điểm ghép backend

Tìm nhanh bằng `grep -rnE "BACKEND|OS-HOOK|MOCK|STAGE" src`.

| Nhãn      | Ở đâu                                          | Việc cần làm                                                    |
|-----------|-------------------------------------------------|-----------------------------------------------------------------|
| `BACKEND` | `backend/mod.rs`, `Backend::inspect_timeline`   | Đọc file FCP7 XML / FCPXML / DRP, trả `TimelineInspection`     |
| `BACKEND` | `app.rs`, `AppRoot::new`                        | Đổi `MockBackend` thành backend thật (một dòng)                 |
| `BACKEND` | `controller.rs`, `add_timelines`                | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng        |
| `BACKEND` | `state.rs`, `ConvertSettings`                   | Chặng 3: lệnh xuất .llc đọc cấu hình ở đây                       |
| `OS-HOOK` | `app.rs`, `dispatch(PickTimelines)`             | Thay file mẫu bằng hộp thoại chọn file của hệ điều hành        |
| `OS-HOOK` | `app.rs`, `dispatch(PickOutputDir)`             | Thay thư mục mẫu bằng hộp thoại chọn thư mục                    |
| `MOCK`    | `backend/mock.rs`                               | Xóa khi đã có backend thật                                      |
| `STAGE`   | `ui/convert_page.rs`, `ui/workspace.rs`         | Thay bằng giao diện thật của Chặng 3 và Chặng 4-5               |

## Lộ trình

1. **Nền tảng và nguồn Timeline XML** (xong).
2. **Chuyển đổi LLC, cấu hình** (xong): khoảng an toàn, 4 bộ lọc loại trừ kèm huy hiệu số bộ lọc đang bật, nơi lưu file `.llc`.
3. **Chuyển đổi LLC, xem trước và kết quả**: danh sách xem trước từng clip, xuất hàng loạt có tiến trình, nhật ký, nút mở thư mục.
4. **Dọn dẹp clip, chọn thư mục và quét**: danh sách thư mục rà soát, quét đối chiếu có tiến trình.
5. **Dọn dẹp clip, xem trước và khu vực chờ xóa**: chọn/bỏ chọn từng file, dung lượng giải phóng, chuyển vào khu vực chờ xóa, khôi phục.
6. **Hoàn thiện**: thông báo, hộp thoại xác nhận, phím tắt, trạng thái lỗi/trống, nối backend thật.
