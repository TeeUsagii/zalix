<div align="center">

<img src="assets/zalux.png" alt="Zalix" width="112" height="112" />

# Zalix

Con của [Zalux](https://github.com/todo-laterx/zalux-r), cháu của Zalo.

Client Zalo desktop viết bằng Rust + GPUI, fork từ Zalux và làm lại giao diện theo kiểu Floating Glass Islands (lấy cảm hứng từ [`fursonek/smooth`](https://github.com/fursonek/smooth)).

[Tải bản mới nhất](https://github.com/TeeUsagii/zalix/releases/latest) · [Releases](https://github.com/TeeUsagii/zalix/releases) · [Spec giao diện](docs/smooth-glass-spec.md) · [Báo lỗi](https://github.com/TeeUsagii/zalix/issues)

</div>

---

## Có gì khác với Zalux?

Zalix giữ nguyên toàn bộ lõi của [Zalux](https://github.com/todo-laterx/zalux-r) (Rust + GPUI, không Electron/WebView) và tập trung sửa lại phần giao diện:

- **Bố cục Floating Glass Islands:** Các cụm chính (Navigation Rail, danh sách hội thoại, khung chat, bảng thông tin) tách thành các khối nổi bo góc có khe hở, viền mảnh 1px và phân tầng nền thay vì chia cột cứng.
- **Window Blur (Mica / Acrylic / Vibrancy):** Hỗ trợ làm mờ nền cửa sổ trên Windows 11 và macOS. Có công tắc bật/tắt trong **Thiết lập -> Chung** để quay về nền đặc hoặc OLED Black nếu muốn.
- **Khung chat & Composer:** Khung nhập tin nhắn gom thành một thanh nổi liền mạch, tin nhắn liên tiếp cùng người gửi được gom cụm tự nhiên.
- **Bộ icon mới:** Chuyển sang nét bo tròn kiểu Phosphor/Fluent, phân biệt trạng thái thường (Regular) và đang chọn (Filled).
- **Nguồn cập nhật riêng:** Auto-updater trỏ trực tiếp về repo `TeeUsagii/zalix`.

Các tính năng lõi từ Zalux vẫn giữ nguyên: ăn ít RAM (~270 MB), gọi thoại/video 1:1 và nhóm, chia sẻ màn hình, lưu tin nhắn thu hồi, khoá PIN (Windows Hello / Touch ID), mã hoá CSDL bằng SQLCipher AES-256 và tìm kiếm FTS5 tiếng Việt không dấu.

## Tải về

Tải trực tiếp tại trang [Releases](https://github.com/TeeUsagii/zalix/releases/latest):

| Nền tảng | File cài đặt | Ghi chú |
|---|---|---|
| Windows (10 1903+ / 11 x64) | `Zalix-Setup-x64.exe` hoặc `zalix-windows-x64.zip` | Đã đóng gói sẵn OpenSSL và ffmpeg, chạy trực tiếp |
| macOS (Apple Silicon / Intel) | `Zalix-macos-arm64.dmg` / `Zalix-macos-x64.dmg` | Hỗ trợ tự cập nhật |
| Linux (x86_64) | `.AppImage`, `.deb`, `.rpm` | Tự cập nhật trên `.AppImage` |

## Tự build từ mã nguồn

```bash
cargo check --bin zalix --locked
cargo run --bin zalix --locked
cargo build --release --locked --bin zalix
```

Chi tiết phụ thuộc theo từng hệ điều hành xem trong [docs/PACKAGING.md](docs/PACKAGING.md).

## Ghi nhận & Giấy phép

- Dự án này là bản fork từ [`todo-laterx/zalux-r`](https://github.com/todo-laterx/zalux-r). Toàn bộ phần lõi giao thức, GPUI, nghe gọi và đồng bộ dữ liệu thuộc về tác giả và cộng tác viên của Zalux.
- Giấy phép: [GPL-3.0-only](LICENSE).
- Zalix là dự án mã nguồn mở độc lập, không liên quan đến VNG Corporation hay Zalo.
