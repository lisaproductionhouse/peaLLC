# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn (`_ChuaSuDung`).

**Trạng thái: Chặng 6, giao diện đã hoàn chỉnh.** Phần đọc XML, ghi `.llc`, duyệt thư mục và chuyển
file đang là giả lập (`MOCK`); khung sườn để nối logic thật nằm ở `src/backend/real.rs`.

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

1. Kéo vài file vào cửa sổ (`.xml`, `.fcpxml`, `.drp` hợp lệ; file khác hiện cảnh báo), hoặc bấm
   "Chọn file…" (thêm file mẫu giả lập).
2. Đổi khoảng an toàn, bật vài bộ lọc, chọn thư mục xuất, **đóng ứng dụng rồi mở lại**: thiết lập
   được khôi phục, còn danh sách timeline và thư mục thì bắt đầu trống.
3. Trang Chuyển đổi LLC: tab Xem trước (danh sách ảo hóa), bấm Chuyển đổi. Khi xong có thông báo
   nổi ở góc dưới phải.
4. Trang Dọn dẹp clip: thêm thư mục, quét, chọn lọc ở tab Clip thừa, di chuyển.
5. Thử các phím tắt bên dưới.

## Phím tắt

| Phím             | Việc                                                             |
|------------------|------------------------------------------------------------------|
| Ctrl/Cmd + 1     | trang Chuyển đổi LLC                                             |
| Ctrl/Cmd + 2     | trang Dọn dẹp clip                                               |
| Ctrl/Cmd + O     | thêm file timeline                                               |
| Ctrl/Cmd + Enter | việc chính của trang (Chuyển đổi, Quét, hoặc mở bước Di chuyển)  |
| Esc              | hủy việc đang chạy, hoặc thoát bước xác nhận di chuyển           |

Bước "Xác nhận di chuyển" cố ý không có phím tắt: phải bấm chuột.

## Thiết lập được ghi nhớ

Khoảng an toàn, bật/tắt và giá trị của 4 bộ lọc, tùy chọn lưu cạnh file gốc và thư mục xuất được lưu
vào file chữ `peaLLC/settings.conf` trong thư mục cấu hình của hệ điều hành
(`%APPDATA%` trên Windows, `~/Library/Application Support` trên macOS, `~/.config` trên Linux).
Danh sách file XML và thư mục footage không được lưu. Xóa file này để về mặc định.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, phím tắt, cửa sổ 960x640
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, các vòng lặp nhịp, lưu thiết lập, bố cục
├─ shortcuts.rs     phím tắt toàn ứng dụng
├─ settings.rs      ghi nhớ thiết lập giữa các lần mở (chỉ thư viện chuẩn)
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ plan.rs          kế hoạch xuất .llc: gộp clip, cộng khoảng an toàn, gộp đoạn, đánh giá bộ lọc
├─ cleanup.rs       logic dọn dẹp: thư mục lồng nhau, quét, đối chiếu clip đã dùng, việc di chuyển
├─ paths.rs         so khớp đường dẫn không phụ thuộc hoa/thường và kiểu dấu gạch
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  ├─ real.rs       khung sườn backend thật (chưa nối, không đụng vào đĩa)
│  └─ mock.rs       MockBackend: "ổ footage" giả lập + hộp thoại giả lập
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ mod.rs            `send` / `emit`: phát UiEvent từ giao diện
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: định tuyến trang, tiêu đề, hàng tab, dải nguồn, khung cuộn
   ├─ convert/          trang Chuyển đổi LLC (mod, config, preview, result)
   ├─ cleanup/          trang Dọn dẹp clip (mod, folders, review, result)
   ├─ page_bar.rs       thanh chuyển trang + trạng thái (đáy cửa sổ)
   ├─ toasts.rs         thông báo nổi
   ├─ widgets.rs        mảnh nhỏ dùng lại (logo, badge, thẻ, tab, chip, tiến trình...)
   └─ icons.rs          icon SVG nhúng sẵn
```

Luồng dữ liệu một chiều:

```text
thao tác (chuột, phím tắt) ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ Backend
                                                                                └▶ AppState
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

Quy tắc ứng dụng nằm trong Rust thuần để giữ nguyên khi nối backend thật:

- `plan.rs`: backend cung cấp `ClipFacts`; kế hoạch xuất được `Controller` tính lại khi timeline
  hoặc cấu hình đổi (`AppState.plan`).
- `cleanup.rs`: backend liệt kê `MediaFile`; một file được coi là đã dùng nếu trùng đường dẫn HOẶC
  trùng tên file với một clip trên timeline (cố ý thận trọng, thà bỏ sót một clip thừa còn hơn đánh
  dấu nhầm một clip đang dùng). Mỗi clip được chuyển vào
  `<thư mục rà soát>/_ChuaSuDung/<đường dẫn con ban đầu>` cùng file đi kèm; không bao giờ xóa file.

Hai danh sách dài (Xem trước, Clip thừa) dùng `uniform_list`: chỉ vẽ dòng đang nhìn thấy, mỗi dòng
phải cao đúng `ROW_HEIGHT`.

## Nối backend thật

1. Cài đặt các hàm trong `src/backend/real.rs` (mỗi hàm ghi rõ việc cần làm và quy tắc an toàn).
2. Trong `AppRoot::new` (app.rs) đổi `MockBackend::new()` thành `RealBackend::new()`.
3. Thay các hộp thoại giả lập ở `app.rs` bằng hộp thoại của hệ điều hành (`OS-HOOK`).
4. Chạy việc nặng ở tác vụ nền và phát `UiEvent` báo tiến độ, rồi bỏ các vòng lặp nhịp thời gian
   giả lập.

Tìm nhanh mọi điểm nối bằng `grep -rnE "BACKEND|OS-HOOK|MOCK" src`.

| Nhãn      | Ở đâu                                                  | Việc cần làm                                              |
|-----------|--------------------------------------------------------|-----------------------------------------------------------|
| `BACKEND` | `backend/real.rs`                                      | Đọc timeline, ghi `.llc`, duyệt thư mục, chuyển file      |
| `BACKEND` | `app.rs`, `AppRoot::new`                               | Đổi `MockBackend` thành `RealBackend`                     |
| `BACKEND` | `app.rs`, `start_*ticker`                              | Thay vòng lặp nhịp bằng tác vụ nền                        |
| `BACKEND` | `controller.rs`, `add_timelines`                       | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng  |
| `BACKEND` | `plan.rs`, `llc_file_name`                             | Kiểm tra quy ước tên `<tên>-proj.llc` với LosslessCut     |
| `OS-HOOK` | `app.rs`, `dispatch(Pick...)`                          | Hộp thoại chọn file / thư mục của hệ điều hành            |
| `OS-HOOK` | `controller.rs`, `OpenOutputDir` / `OpenHoldingDir`    | Mở thư mục bằng trình quản lý file                        |
| `MOCK`    | `backend/mock.rs`                                      | Xóa khi backend thật đã đủ                                |

## Lộ trình

1. Nền tảng và nguồn Timeline XML (xong).
2. Chuyển đổi LLC, cấu hình (xong).
3. Chuyển đổi LLC, xem trước và kết quả (xong).
4. Dọn dẹp clip, chọn thư mục và quét (xong).
5. Dọn dẹp clip, xem trước và di chuyển (xong).
6. Hoàn thiện (xong): ghi nhớ thiết lập, thông báo nổi, phím tắt, danh sách xem trước ảo hóa, sửa bố
   cục, khung sườn backend thật.
