# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn (`_ChuaSuDung`).

**Trạng thái: Chặng 5** (toàn bộ giao diện của hai tính năng). Toàn bộ dữ liệu đang là giả lập
(`MOCK`), chưa có logic đọc/ghi file thật.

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
   "Chọn file…" (thêm file mẫu giả lập). Mỗi timeline hợp lệ dùng một phần của "ổ footage" giả lập
   (khoảng 400 file); cùng một file dùng ở nhiều timeline được gộp lại.
2. Trang **Chuyển đổi LLC**: tab Cấu hình, Xem trước, rồi bấm Chuyển đổi ở thanh dưới (xem Kết quả).
3. Trang **Dọn dẹp clip**:
   - Tab Thư mục: bấm "Thêm thư mục…" vài lần (ba thư mục footage, rồi hai thư mục cố tình lồng
     vào chúng để thấy cảnh báo cha-con). Bấm "Quét và so sánh". Nạp ít timeline thì hơn một nửa
     file bị đánh dấu chưa dùng và hiện cảnh báo nổi bật.
   - Tab Clip thừa: danh sách ảo hóa chiếm trọn chiều cao. Gõ vào ô tìm kiếm (ví dụ `Day2` hoặc
     `B001`), lọc nhanh Tất cả / Sẽ chuyển / Giữ lại, bấm một dòng để chọn hoặc bỏ chọn, thử
     "Chọn tất cả" và "Bỏ chọn tất cả" (chỉ tác động lên các clip đang hiển thị).
   - Bấm **Di chuyển file**: thanh dưới chuyển sang bước xác nhận (nền cam). Xác nhận để xem tiến
     trình ở tab Kết quả, kèm nút Mở cho từng thư mục `_ChuaSuDung`.
4. Thử thêm/xóa timeline hoặc thư mục sau khi quét: kết quả quét cũ bị bỏ vì không còn đúng.
5. Thả một thư mục thật vào cửa sổ khi đang ở trang Dọn dẹp clip: nó được thêm làm thư mục rà soát.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, cửa sổ 960x640
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, nhịp thời gian giả lập, ghép bố cục
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ plan.rs          kế hoạch xuất .llc: gộp clip, cộng khoảng an toàn, gộp đoạn, đánh giá bộ lọc
├─ cleanup.rs       logic dọn dẹp: thư mục lồng nhau, quét, đối chiếu clip đã dùng, dựng việc di chuyển
├─ paths.rs         so khớp đường dẫn không phụ thuộc hoa/thường và kiểu dấu gạch
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  └─ mock.rs       MockBackend: "ổ footage" giả lập + hộp thoại giả lập  ← xóa khi có backend thật
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ mod.rs            `send` / `emit`: phát UiEvent từ giao diện
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: định tuyến theo trang, tiêu đề, hàng tab, dải nguồn dữ liệu
   ├─ convert/          trang Chuyển đổi LLC
   │  ├─ mod.rs           bố cục, hàng tab Cấu hình / Xem trước / Kết quả
   │  ├─ config.rs        khoảng an toàn, lưới bộ lọc 2x2, nơi lưu; các ô nhập số
   │  ├─ preview.rs       danh sách xem trước với thanh đoạn cắt
   │  └─ result.rs        kết quả, nhật ký, thanh hành động (nút Chuyển đổi)
   ├─ cleanup/          trang Dọn dẹp clip
   │  ├─ mod.rs           bố cục, hàng tab, thanh hành động (quét, xác nhận, di chuyển)
   │  ├─ folders.rs       thư mục rà soát, cảnh báo lồng nhau, kết quả quét
   │  ├─ review.rs        danh sách clip thừa ảo hóa: tìm kiếm, lọc, chọn
   │  └─ result.rs        kết quả di chuyển, thư mục _ChuaSuDung, nhật ký lỗi
   ├─ page_bar.rs       thanh chuyển trang + trạng thái (đáy cửa sổ)
   ├─ widgets.rs        mảnh nhỏ dùng lại (logo, badge, thẻ, tab, chip, tiến trình...)
   └─ icons.rs          icon SVG nhúng sẵn
```

Luồng dữ liệu một chiều:

```text
thao tác ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ Backend (trait)
                                                                └▶ AppState
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

Quy tắc ứng dụng nằm trong Rust thuần để giữ nguyên khi nối backend thật; backend chỉ cung cấp
dữ kiện và thực hiện thao tác với đĩa:

- `plan.rs`: backend cung cấp `ClipFacts`; `plan::build` quyết định xuất hay bỏ qua ở mỗi lần vẽ.
- `cleanup.rs`: backend liệt kê `MediaFile` (`Backend::list_media`); `cleanup::advance` quyết định
  đã dùng hay chưa (trùng đường dẫn HOẶC trùng tên file với một clip trên timeline; cố ý thận
  trọng, thà bỏ sót một clip thừa còn hơn đánh dấu nhầm một clip đang dùng).
  `cleanup::prepare_move` dựng việc di chuyển: mỗi clip đi vào
  `<thư mục rà soát>/_ChuaSuDung/<đường dẫn con ban đầu>` cùng các file đi kèm; backend chỉ thực
  hiện việc chuyển (`Backend::move_to_holding`) và KHÔNG BAO GIỜ xóa file.

Danh sách clip thừa dùng `uniform_list` của GPUI: chỉ vẽ các dòng đang nhìn thấy nên mượt kể cả
khi có hàng nghìn clip. Mỗi dòng phải cao đúng `ROW_HEIGHT`. Trạng thái chọn nằm ở
`AppState.review` (không nằm trong phần tử giao diện).

Ô nhập số và ô tìm kiếm: các `InputState` của GPUI Kit chỉ là bộ đệm soạn thảo của giao diện.
Gõ xong thì `watch` (hoặc bộ lắng nghe ở `CleanupInputs`) phát `UiEvent`; giá trị chuẩn nằm ở
`AppState`.

Kích thước các cột trong lưới bộ lọc là các hằng số ở cuối `ui/convert/config.rs`
(`NAME_WIDTH`, `FIELD_WIDTH`, `CONTROL_WIDTH`, `TILE_MIN_WIDTH`) nếu cần chỉnh cho khớp với
phông chữ của máy bạn.

## Điểm ghép backend

Tìm nhanh bằng `grep -rnE "BACKEND|OS-HOOK|MOCK|STAGE" src`.

| Nhãn      | Ở đâu                                                | Việc cần làm                                                                  |
|-----------|-------------------------------------------------------|-------------------------------------------------------------------------------|
| `BACKEND` | `backend/mod.rs`, `Backend::inspect_timeline`         | Đọc FCP7 XML / FCPXML / DRP, trả `ClipFacts` của từng clip                    |
| `BACKEND` | `backend/mod.rs`, `Backend::export_llc`               | Ghi file `.llc` thật; báo `Overwrote` nếu file đã tồn tại                     |
| `BACKEND` | `backend/mod.rs`, `Backend::list_media`               | Duyệt thư mục, trả `MediaFile` kèm sidecar; bỏ qua `_ChuaSuDung`              |
| `BACKEND` | `backend/mod.rs`, `Backend::move_to_holding`          | Chuyển clip và file đi kèm vào `_ChuaSuDung` (rename; khác ổ thì sao chép rồi mới bỏ bản gốc); không xóa, không ghi đè |
| `BACKEND` | `app.rs`, `AppRoot::new`                              | Đổi `MockBackend` thành backend thật (một dòng)                               |
| `BACKEND` | `app.rs`, `start_ticker` / `start_scan_ticker` / `start_move_ticker` | Bỏ vòng lặp nhịp thời gian; chạy việc nặng ở tác vụ nền và phát `UiEvent` |
| `BACKEND` | `controller.rs`, `add_timelines`                      | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng                      |
| `BACKEND` | `plan.rs`, `llc_file_name`                            | Kiểm tra quy ước tên `<tên>-proj.llc` với bản LosslessCut bạn dùng            |
| `OS-HOOK` | `app.rs`, `dispatch(PickTimelines / PickOutputDir / PickScanFolder)` | Thay dữ liệu mẫu bằng hộp thoại chọn file / thư mục của hệ điều hành |
| `OS-HOOK` | `controller.rs`, `OpenOutputDir` / `OpenHoldingDir`   | Mở thư mục bằng trình quản lý file của hệ điều hành                           |
| `MOCK`    | `backend/mock.rs`                                     | Xóa khi đã có backend thật                                                    |
| `STAGE`   | `ui/convert/preview.rs`                               | Danh sách xem trước của trang Chuyển đổi chưa ảo hóa (tối đa 300 dòng)        |

## Lộ trình

1. **Nền tảng và nguồn Timeline XML** (xong).
2. **Chuyển đổi LLC, cấu hình** (xong).
3. **Chuyển đổi LLC, xem trước và kết quả** (xong).
4. **Dọn dẹp clip, chọn thư mục và quét** (xong).
5. **Dọn dẹp clip, xem trước và di chuyển** (xong): danh sách clip thừa ảo hóa với tìm kiếm, lọc nhanh, chọn/bỏ chọn (file đi kèm đi theo clip chính), cảnh báo tỷ lệ chưa dùng cao, bước xác nhận, di chuyển vào `_ChuaSuDung` giữ cấu trúc thư mục con, kết quả kèm nút mở thư mục.
6. **Hoàn thiện**: ghi nhớ thiết lập (khoảng an toàn, bộ lọc, nơi lưu), thông báo, phím tắt, trạng thái lỗi/trống, ảo hóa danh sách xem trước của trang Chuyển đổi, nối backend thật.
