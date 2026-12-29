<div align="center">

<img src="assets/zalux.png" alt="Zalix Logo" width="128" height="128" />

# ✨ Zalix

### **Con của [Zalux](https://github.com/todo-laterx/zalux-r), cháu của Zalo.**

*Ứng dụng nhắn tin & gọi điện máy tính viết thuần **Rust + GPUI**, khoác lên mình ngôn ngữ thiết kế **Floating Glass Islands (Liquid Glass)** — tĩnh tại, trong mờ, tách khối sắc nét ở 120Hz.*

<p>
  <a href="https://github.com/TeeUsagii/zalix/releases/latest">
    <img src="https://img.shields.io/github/v/release/TeeUsagii/zalix?style=for-the-badge&color=0A84FF&label=Release" alt="Latest Release" />
  </a>
  <a href="https://github.com/TeeUsagii/zalix/actions">
    <img src="https://img.shields.io/github/actions/workflow/status/TeeUsagii/zalix/release.yml?style=for-the-badge&label=Build" alt="Build Status" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--3.0-30D158?style=for-the-badge" alt="License GPL-3.0" />
  </a>
  <img src="https://img.shields.io/badge/Rust-GPUI%20120Hz-F5A524?style=for-the-badge&logo=rust&logoColor=white" alt="Rust + GPUI" />
</p>

[**Tải về bản mới nhất**](https://github.com/TeeUsagii/zalix/releases/latest) · [**Tất cả bản phát hành**](https://github.com/TeeUsagii/zalix/releases) · [**Đặc tả giao diện Glass**](docs/smooth-glass-spec.md) · [**Báo lỗi / Góp ý**](https://github.com/TeeUsagii/zalix/issues)

</div>

---

## 🧬 Phả hệ của Zalix

> **Zalo** (ông nội) ➔ **[Zalux (`todo-laterx/zalux-r`)](https://github.com/todo-laterx/zalux-r)** (cha — lõi Rust + GPUI siêu nhẹ) ➔ **Zalix (`TeeUsagii/zalix`)** (con — tái thiết kế giao diện theo phong cách *Floating Glass Islands / Liquid Glass*).

**Zalix** kế thừa 100% sức mạnh thuần Rust + GPUI từ **Zalux** (không Electron, không WebView, dựng thẳng lên DirectX / Metal / Vulkan), đồng thời làm mới toàn diện trải nghiệm thị giác theo cảm hứng [`fursonek/smooth`](https://github.com/fursonek/smooth):

---

## 🪟 Điểm mới nổi bật trên Zalix

- **Floating Glass Islands (Liquid Glass):**
  - Tách bố cục thành các **đảo kính nổi độc lập** (*Navigation Rail Island*, *Conversation Island*, *Chat Island*, *Info Island*) với khe hở thoáng, bo góc mềm `18px–20px`, phân tầng 3 lớp kính (`Canvas → Island → Elevated`) và viền bắt sáng `1px` specular tinh tế.
  - Hỗ trợ **Window Blur / Glass Transparency** (Mica/Acrylic trên Windows 11, Vibrancy trên macOS) kèm công tắc bật/tắt ngay trong **Thiết lập → Chung** để chuyển mượt về nền đặc khi cần tối ưu hiệu năng hoặc bật **Đen thuần OLED**.
  - **Floating Capsule Composer** liền mạch nổi gọn phía trên vùng tin nhắn, bo góc `20px`, kèm bong bóng tin nhắn gom cụm tự nhiên.
- **Hệ thống Icon Phosphor / Fluent (Soft Rounded + Active Filled):**
  - Toàn bộ icon SVG raster hóa trực tiếp trên GPU với nét bo tròn mềm (`stroke-width="1.85"`), phân tách rõ trạng thái **Regular** khi nghỉ và **Filled** khi đang chọn.
- **Kế thừa trọn vẹn sức mạnh lõi từ Zalux:**
  - **Siêu nhẹ (~270 MB RAM):** Nhẹ hơn ~6× so với ứng dụng Electron, mượt mà 120Hz trên cả kho tin nhắn lớn.
  - **Nghe gọi 1:1 & họp nhóm:** Engine gọi thoại/video thuần Rust (Opus, H.264, SRTP/Zavi SFU), chia sẻ màn hình, lọc ồn RNNoise.
  - **Nhắn tin & làm việc đủ đầy:** Định dạng `Aa` / ZStyle, emoji sprite inline, bình chọn nhóm (Poll), nhắc hẹn, Lightbox ảnh/video, chụp màn hình + OCR cục bộ.
  - **Riêng tư & bảo mật tại chỗ:** Khoá ứng dụng PIN 6 số (Argon2id + Windows Hello / Touch ID), lưu tin nhắn đã thu hồi, ẩn hội thoại PIN 4 số, mã hoá CSDL **SQLCipher AES-256** + **OS Keyring**, tìm kiếm FTS5 tiếng Việt không dấu `< 50ms`.
  - **Tự động cập nhật:** Kiểm tra và tải bản mới trực tiếp từ **`TeeUsagii/zalix`** (xác thực `SHA-256` + `Ed25519`).

---

## 📦 Tải về & Cài đặt

Tải trực tiếp tại [**GitHub Releases (`TeeUsagii/zalix`)**](https://github.com/TeeUsagii/zalix/releases/latest):

| Hệ điều hành | Đồ họa GPU | Gói cài đặt | Tự động cập nhật |
|---|---|---|---|
| **Windows** (10 1903+ / 11 x64) | DirectX GPUI | `Zalix-Setup-x64.exe` (Cài đặt, không cần UAC) · `zalix-windows-x64.zip` (Portable) | Hỗ trợ trực tiếp |
| **macOS** (Apple Silicon & Intel) | Metal GPUI | `Zalix-macos-arm64.dmg` · `Zalix-macos-x64.dmg` · `.app.tar.gz` | Hỗ trợ trực tiếp |
| **Linux** (x86_64 · Wayland & X11) | Vulkan GPUI | `.AppImage` · `.deb` (Ubuntu/Debian) · `.rpm` (Fedora) | Hỗ trợ trên `.AppImage` |

> **Lưu ý Windows:** Yêu cầu Windows 10 phiên bản 1903 (build 18362) trở lên hoặc Windows 11 x64. Bản phát hành trên GitHub Releases đã link tĩnh OpenSSL và đóng gói sẵn `ffmpeg.exe` / `ffprobe.exe` — tải về chạy ngay không cần cài thêm thư viện ngoài.

---

## 🛠️ Tự biên dịch từ mã nguồn

```bash
# Kiểm tra biên dịch
cargo check --bin zalix --locked

# Chạy bản phát triển
cargo run --bin zalix --locked

# Build bản phát hành tối ưu
cargo build --release --locked --bin zalix
```

Xem thêm yêu cầu thư viện hệ thống theo từng OS tại [docs/PACKAGING.md](docs/PACKAGING.md) và đặc tả thiết kế giao diện tại [docs/smooth-glass-spec.md](docs/smooth-glass-spec.md).

---

## 🙏 Ghi nhận & Giấy phép

- **Zalix** là bản fork giao diện & tùy biến cá nhân phát triển dựa trên dự án mã nguồn mở tuyệt vời **[`todo-laterx/zalux-r`](https://github.com/todo-laterx/zalux-r)** (Zalux Rush). Toàn bộ công lao xây dựng lõi giao thức, GPUI runtime, engine nghe gọi và đồng bộ thuộc về đội ngũ tác giả & cộng tác viên Zalux.
- Phát hành theo cùng giấy phép gốc **[GNU General Public License v3.0 (`GPL-3.0-only`)](LICENSE)**.
- **Tuyên bố miễn trừ:** Zalix là dự án mã nguồn mở độc lập, **không** liên kết, tài trợ hay đại diện cho VNG Corporation / Zalo.
