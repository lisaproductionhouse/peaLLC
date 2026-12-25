# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn (`_ChuaSuDung`).

**Trạng thái:** giao diện GPUI đã nối với lõi xử lý thật (chuyển từ bản egui): đọc FCP7 XML,
ghi `.llc`, duyệt thư mục và chuyển file đều đụng tới đĩa thật, chạy ở luồng nền.

## Chạy thử

```bash
cargo run
cargo test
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

1. Trong DaVinci Resolve xuất timeline dạng **FCP 7 XML** (`.xml`), rồi kéo file vào cửa sổ hoặc
   bấm "Chọn file…". `.fcpxml` và `.drp` hiện chưa đọc được (sẽ báo lý do ngay trên dòng file).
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
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, hộp thoại, chạy việc nền, bố cục
├─ effects.rs       việc nặng chạy nền (Effect) và kết quả trả về (UiEvent)
├─ shortcuts.rs     phím tắt toàn ứng dụng
├─ settings.rs      ghi nhớ thiết lập giữa các lần mở (chỉ thư viện chuẩn)
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ plan.rs          kế hoạch xuất .llc: gộp clip, cộng khoảng an toàn, gộp đoạn, đánh giá bộ lọc
├─ cleanup.rs       logic dọn dẹp: thư mục lồng nhau, quét, đối chiếu clip đã dùng, việc di chuyển
├─ paths.rs         so khớp đường dẫn không phụ thuộc hoa/thường và kiểu dấu gạch
├─ controller.rs    xử lý sự kiện: cập nhật state, giao việc nặng
├─ backend/
│  ├─ mod.rs        trait `Backend`
│  └─ real.rs       `RealBackend`: nối trait với `engine/`
├─ engine/          LÕI XỬ LÝ (thuần Rust, chuyển từ bản egui)
│  ├─ xml_parser.rs đọc FCP7 XML: clipitem, Time Remap, khác FPS
│  ├─ timeline.rs   từ kết quả đọc XML ra dữ kiện từng file media
│  ├─ pathurl.rs    đổi `pathurl` trong XML ra đường dẫn hệ điều hành
│  ├─ llc.rs        nội dung và ghi file `.llc`
│  ├─ scan.rs       liệt kê mọi file, gắn file đi kèm vào video/audio/ảnh
│  └─ mover.rs      chuyển clip vào `_ChuaSuDung` (không ghi đè, lỗi giữa chừng thì hoàn lại)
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
thao tác (chuột, phím tắt) ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ AppState
                                ▲                                                 └▶ Effect
                                └──── luồng nền: effects::perform ─▶ Backend ─▶ engine
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

Quy tắc ứng dụng nằm trong Rust thuần:

- `plan.rs`: backend cung cấp `ClipFacts`; kế hoạch xuất được `Controller` tính lại khi timeline
  hoặc cấu hình đổi (`AppState.plan`).
- `cleanup.rs`: backend liệt kê mọi file (video, audio, ảnh và file khác) dưới dạng `MediaFile`.
  Một file được coi là đã dùng nếu trùng đường dẫn HOẶC trùng tên file với một file mà timeline khai
  báo (cố ý thận trọng, thà bỏ sót một clip thừa còn hơn đánh dấu nhầm một clip đang dùng). Chuỗi ảnh
  (`shot.[0001-0100].exr`, hoặc file `.dpx` `.exr` `.cin` `.tga` đánh số) được giữ cả chuỗi. File
  timeline đang nạp không bao giờ bị đề xuất; `.llc` đi theo clip của nó. Mỗi mục được chuyển vào
  `<thư mục rà soát>/_ChuaSuDung/<đường dẫn con ban đầu>` cùng file đi kèm; không bao giờ xóa file.

Hai danh sách dài (Xem trước, Clip thừa) dùng `uniform_list`: chỉ vẽ dòng đang nhìn thấy, mỗi dòng
phải cao đúng `ROW_HEIGHT`.

## Việc nền và an toàn dữ liệu

- Đọc XML, liệt kê thư mục, ghi `.llc` và chuyển file chạy trên `background_executor`; giao diện
  chỉ nhận kết quả qua `UiEvent`. Ghi `.llc` và chuyển file làm lần lượt từng file/clip; bấm Hủy thì
  việc đang dở vẫn làm xong, phần còn lại dừng.
- Không bao giờ xóa footage và không ghi đè khi chuyển: đích đã có thì thêm hậu tố ` (2)`. Khác ổ
  đĩa thì sao chép, kiểm tra đủ dung lượng rồi mới bỏ bản gốc. Một clip lỗi giữa chừng được trả lại
  chỗ cũ.
- File `.llc` đã có sẽ được ghi đè (nhật ký báo rõ).
- Nhiều clip trùng tên cùng ghi vào thư mục xuất chung được tách vào thư mục con đặt theo thư mục
  gốc (ví dụ `Card1/`, `Card2/`), tên file `.llc` giữ nguyên. File lưu cạnh video thì không đổi.

## Lộ trình

1. Nền tảng và nguồn Timeline XML (xong).
2. Chuyển đổi LLC, cấu hình (xong).
3. Chuyển đổi LLC, xem trước và kết quả (xong).
4. Dọn dẹp clip, chọn thư mục và quét (xong).
5. Dọn dẹp clip, xem trước và di chuyển (xong).
6. Hoàn thiện (xong): ghi nhớ thiết lập, thông báo nổi, phím tắt, danh sách xem trước ảo hóa, sửa bố
   cục, khung sườn backend thật.
7. Nối lõi xử lý của bản egui (xong).
