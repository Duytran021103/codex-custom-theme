# Codex Custom Theme

[![Rust stable](https://img.shields.io/badge/Rust-stable-B9471A?labelColor=242B3B)](#build-from-source)
[![Windows x64](https://img.shields.io/badge/Windows-x64-0969B5?labelColor=242B3B)](#install-and-launch)
[![Latest release](https://img.shields.io/github/v/release/Duytran021103/codex-custom-theme?label=Release&labelColor=242B3B&color=7042C1)](https://github.com/Duytran021103/codex-custom-theme/releases/latest)
[![Total release downloads](https://img.shields.io/github/downloads/Duytran021103/codex-custom-theme/total?label=Downloads&labelColor=242B3B&color=11795B)](https://github.com/Duytran021103/codex-custom-theme/releases)

**[Tải bản Windows x64 · Download v0.1.0 (6.05 MiB)](https://github.com/Duytran021103/codex-custom-theme/releases/download/v0.1.0/Codex-Custom-Theme-v0.1.0-windows-x64.zip)**　·　[Release notes](https://github.com/Duytran021103/codex-custom-theme/releases/tag/v0.1.0)

[Tiếng Việt](#tiếng-việt) · [English](#english) · [Demo](#demo) · [Custom Theme Studio](#custom-theme-studio) · [SHA-256](#sha-256) · [Build from source](#build-from-source)

## Demo

Trong đoạn chat mẫu, mở **✧ Custom theme**, tắt **Giao diện tùy chỉnh** rồi đóng Studio. Nhấn **Ctrl + Alt + T** để bật lại ngay với hình nền và màu sắc đã chọn.

In this sample chat, open **✧ Custom theme**, switch off **Giao diện tùy chỉnh** and close Studio. Press **Ctrl + Alt + T** to restore the same wallpaper and colors.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/theme-shortcut.png">
  <img src="docs/images/theme-demo.gif" width="860" alt="Turn the theme off in Studio, see the default chat, then press Ctrl + Alt + T to bring back the Horizon wallpaper and gold borders.">
</picture>

[Xem GIF · Watch demo (13 s)](docs/images/theme-demo.gif) · [Đổi hình nền và màu sắc · Wallpapers, presets and Auto-Accent (16 s)](https://raw.githubusercontent.com/Duytran021103/codex-custom-theme/67e6cbeba168c7079657313acb9ff92b5fee70d4/docs/images/theme-demo.gif)

Giải nén toàn bộ ZIP rồi nhấp đúp **`README.html`** để xem hướng dẫn tiếng Việt và tiếng Anh, 4 ảnh và 2 GIF ngoại tuyến trong trình duyệt. Không cần trình đọc Markdown. Giữ tệp này cùng cấp với các thư mục `docs` và `wallpapers`.

Extract the entire ZIP and double-click **`README.html`** to view the Vietnamese and English guide, four screenshots and two GIFs offline in your browser. No Markdown reader is required. Keep this file alongside the `docs` and `wallpapers` folders.

<details>
<summary>Xem từng bước · Still images</summary>

**1. Tắt trong Studio · Turn off in Studio**

<p align="center">
  <a href="docs/images/theme-paused.png"><img src="docs/images/theme-paused.png" width="640" alt="Giao diện tùy chỉnh is set to Đang tắt. Studio keeps your settings."></a>
</p>

**2. Bật lại bằng Ctrl + Alt + T · Turn back on with Ctrl + Alt + T**

![Horizon wallpaper restored in a sample chat with the Ctrl, Alt and T keys highlighted](docs/images/theme-shortcut.png)

</details>

<details>
<summary>Ảnh chụp giao diện Codex · Codex screenshot</summary>

![Codex Desktop with the Horizon wallpaper, transparent sidebar and matching chat frames](docs/images/codex-theme.png)

*Ảnh chụp Codex với hình nền Horizon. Tên dự án, tên cuộc trò chuyện và tin nhắn đã được thay bằng nội dung mẫu.*

*Codex Desktop with the Horizon wallpaper. Project names, chat titles and messages are samples.*

</details>

## Custom Theme Studio

**Bật hoặc tắt ngay** · Khi cửa sổ Codex đang được chọn, nhấn **Ctrl + Alt + T** hoặc mở **✧ Custom theme → Giao diện tùy chỉnh**. Thay đổi có hiệu lực ngay, không cần mở lại Codex. Khi tắt, bạn có thể bấm **✧ Custom theme** có nhãn **Tắt** để bật lại.

**Toggle instantly** · With Codex focused, press **Ctrl + Alt + T** or open **✧ Custom theme → Giao diện tùy chỉnh**. No restart is needed. When the theme is off, the **✧ Custom theme** button stays in the sidebar with a **Tắt** (Off) badge so you can turn it back on.

<p align="center">
  <a href="docs/images/theme-studio.png">
    <img src="docs/images/theme-studio.png" width="580" alt="Custom Theme Studio with the Giao diện tùy chỉnh switch turned on, Ctrl + Alt + T, dimming, reply frames, eight presets and the Cosmic album">
  </a>
</p>

### Khung câu trả lời · Reply frames

Mở **✧ Custom theme** ở đầu thanh bên. Trong **Khung câu trả lời**, chọn **Giống câu hỏi** để dùng cùng kiểu viền với tin nhắn của bạn, hoặc **Không khung** để đọc trực tiếp trên nền. Cấu hình dùng kiểu cũ sẽ tự chuyển sang **Giống câu hỏi**.

Open **✧ Custom theme** at the top of the sidebar. Under **Khung câu trả lời**, choose **Giống câu hỏi** for a frame matching your messages or **Không khung** for unframed replies. Settings that use the retired style automatically switch to **Giống câu hỏi**.

<details>
<summary>Hai hình nền đi kèm · Included wallpapers</summary>

| Horizon | Orbit |
| :---: | :---: |
| ![Horizon, bình minh trên đường chân trời](wallpapers/Cosmic/Horizon.jpg) | ![Orbit, a blue and violet starfield](wallpapers/Cosmic/Orbit.jpg) |

</details>

## Tiếng Việt

[Mã Rust](src/) khởi chạy Codex, xử lý ảnh nền và lưu cấu hình. [JavaScript và CSS](engine/) hiển thị giao diện theme và bảng Custom Theme Studio.

Tùy biến Codex với 8 preset, 2 hình nền 2560 × 1440, màu nhấn theo ảnh và tùy chọn bật hoặc tắt khung trả lời. Bạn cũng có thể dùng album ảnh của mình. Ảnh nền trong chat luôn sắc nét, còn các tab khác dùng ảnh mờ tạo sẵn để tránh làm mờ trực tiếp khi cuộn.

**Yêu cầu** · Windows x64 và ứng dụng desktop gói **OpenAI.Codex** có bí danh `chatgpt-desktop.exe`. Phiên bản tham chiếu là `26.1218.6710.0`. Tiện ích độc lập do cộng đồng phát triển. Các bản cập nhật Codex có thể thay đổi giao diện hoặc cách mở cổng gỡ lỗi.

### Mở lần đầu

1. Cài Codex, mở ứng dụng và đăng nhập như thường lệ. Lưu công việc rồi **thoát hẳn Codex** bằng **Quit** ở khay hệ thống. Nếu đang dùng daemon theme cũ, hãy dừng nó trước.
2. [Tải ZIP cho Windows x64](https://github.com/Duytran021103/codex-custom-theme/releases/download/v0.1.0/Codex-Custom-Theme-v0.1.0-windows-x64.zip). Chọn **Extract All / Giải nén tất cả** vào thư mục cá nhân bạn có quyền ghi. Giữ nguyên các tệp bên trong.
3. Nhấp đúp **Codex Theme.exe**. Đọc thông báo và chọn **Yes** nếu đồng ý. Codex sẽ mở lại với tài khoản hiện tại.
4. Mở một đoạn chat. Khi thấy **✧ Custom theme** trên thanh bên, bấm để mở Studio. Bấm **⏭** để đổi ảnh nhanh.

Những lần sau, mở **Codex Theme.exe** để có theme. Bạn có thể tạo lối tắt đến tệp này trên Desktop. Bản Windows chạy trực tiếp, không cần cài Rust hoặc quyền quản trị. Mục **Source code (zip)** trên GitHub dành cho người muốn tự biên dịch.

> **Quyền truy cập** · Launcher chưa ký số. Chỉ chạy tệp từ nguồn bạn tin cậy. Tiện ích dùng CDP để áp dụng giao diện trong cửa sổ Codex. Nó yêu cầu cổng ngẫu nhiên trên `127.0.0.1`. Chương trình khác trên cùng máy có thể điều khiển phiên qua cổng này. Chỉ dùng trên máy tin cậy, không chuyển tiếp cổng, không tắt tính năng bảo vệ Windows. Thoát hẳn Codex khi dùng xong.

### Chỉnh trong Studio

Theme ghi nhớ trạng thái bật/tắt cùng các thiết lập trong `data\theme_config.json`. Khi tắt, Codex trở về giao diện gốc, theme giải phóng ảnh nền đang dùng và giữ lại lựa chọn ảnh, màu cùng kiểu khung. Lần sau mở bằng **Codex Theme.exe**, bạn có thể tiếp tục ở trạng thái đã lưu. Cấu hình cũ chưa có trường `enabled` sẽ mặc định bật.

| Muốn làm gì | Cách làm |
| --- | --- |
| Bật hoặc tắt theme | Gạt **Giao diện tùy chỉnh** ở đầu Studio hoặc nhấn **Ctrl + Alt + T** trong Codex. |
| Dùng ảnh riêng | **+ Thêm thư mục** và chọn thư mục chứa JPG, PNG, WebP, BMP hoặc GIF. Ảnh vẫn ở vị trí cũ. |
| Mang cả album theo khi di chuyển thư mục | Tạo thư mục con trong `wallpapers`, chép ảnh vào đó rồi mở lại theme. Giữ album `Cosmic` làm dự phòng. |
| Đổi màu | Chọn preset để áp dụng ngay. Bật **Tự pha màu theo ảnh** để lấy màu từ hình nền. |
| Đọc chat dễ hơn | Chỉnh độ tối, chọn kiểu khung và độ trong suốt câu trả lời. Chat giữ ảnh sắc nét. Các tab khác dùng ảnh mờ tạo sẵn. |
| Sao lưu | **Xuất JSON** tạo `theme-export.json` trong thư mục ứng dụng. **Nhập JSON** gộp các thư mục ảnh có trên máy, kể cả thư mục ngoài `wallpapers`. Nếu thiếu album đang chọn, Studio giữ nguyên cấu hình hiện tại. Tệp xuất có thể chứa đường dẫn cá nhân. |

### Khi gặp lỗi

- **Sau khi Codex cập nhật** — Theme tự kết nối lại khi cổng cục bộ sẵn sàng và thử các dấu hiệu giao diện dự phòng. Nếu hiện lời nhắc, chọn **Yes**, lưu công việc rồi chọn **Quit** ở khay hệ thống trong 2 phút để mở lại một lần. Chọn **No** để giữ nguyên phiên. Theme không tự đóng Codex.
- **Kiểm tra kết nối** — Chạy `.\tools\codex-theme.exe status` trong thư mục giải nén. `localCDP` cho biết có tìm thấy cửa sổ qua cổng cục bộ thuộc Codex hay không. Dùng `.\tools\codex-theme.exe verify` để kiểm tra giao diện khi đang mở chat.
- **Bản vá giao diện** — Có thể thay `engine/theme.css` và `selectors.json` từ nguồn tin cậy ngay khi theme đang chạy. Theme kiểm tra thay đổi sau vài giây và có bản dự phòng tích hợp. Theme không tự tải bản vá từ mạng.
- **Mở lên vẫn như cũ** — Nếu thấy nhãn **Tắt**, nhấn **Ctrl + Alt + T**. Nếu không thấy **✧ Custom theme**, kiểm tra ứng dụng đã thoát cả ở khay hệ thống, bật bí danh `chatgpt-desktop.exe` trong Windows **App execution aliases**, rồi mở đúng launcher. Đừng chạy hai bản theme cùng lúc.
- **Cấu hình lỗi** — Thoát Codex, chờ khoảng 15 giây, đổi tên `data\theme_config.json` để giữ bản cũ, rồi mở lại. Mặc định được đọc từ `theme_config.json` ở thư mục gốc.
- **Kiểm tra** — Trong PowerShell tại thư mục giải nén, chạy `.\tools\codex-theme.exe check` để thử đọc album và tạo cache. Khi đang mở chat, chạy `.\tools\codex-theme.exe verify`. Mong đợi `"ok": true` và `"liveBlur": 0`. Nếu cần báo lỗi, chỉ gửi phiên bản và kết quả kiểm tra đã xem lại. Giữ riêng thư mục `data` và JSON xuất ra.
- **Kết thúc phiên hoặc gỡ** — Công tắc chỉ tắt giao diện tùy chỉnh. Kết nối gỡ lỗi cục bộ vẫn hoạt động để có thể bật lại. Để kết thúc phiên, thoát hẳn Codex. Sau khoảng 15 giây, mở ứng dụng bằng biểu tượng gốc. Muốn gỡ thì sao lưu ảnh của bạn trước khi xóa thư mục giải nén và lối tắt tự tạo. Launcher không sửa gói MSIX, không thay lối tắt gốc và không cài dịch vụ.
- **Cập nhật** — Giải nén bản mới vào thư mục khác. Chuyển album riêng và cấu hình sau khi đã sao lưu. Giữ bộ `selectors.json` đi kèm bản mới.

## English

[Rust](src/) launches Codex, processes wallpapers and saves settings. [JavaScript and CSS](engine/) render the theme and Custom Theme Studio.

Personalize Codex with eight presets, two 2560 × 1440 wallpapers, automatic accent colors and optional reply frames. Chat backgrounds stay sharp. Other tabs can use a pre-rendered soft image to avoid live blur while scrolling.

**Requirements** · Windows x64 and the **OpenAI.Codex** desktop package with the `chatgpt-desktop.exe` alias. The reference version is `26.1218.6710.0`. This community theme has Vietnamese controls. Future desktop updates may change the UI or disable debugging.

### Install and launch

1. Install Codex, sign in, save your work and **Quit** from the system tray. Stop any older theme daemon.
2. [Download the Windows x64 ZIP](https://github.com/Duytran021103/codex-custom-theme/releases/download/v0.1.0/Codex-Custom-Theme-v0.1.0-windows-x64.zip) and **Extract All** to a writable personal folder. Keep the folder together. The prebuilt ZIP requires no Rust installation or administrator privileges. GitHub's **Source code** archives require a build.
3. Run **Codex Theme.exe** as your normal user. Review the first-run prompt. Use this launcher each time you want the theme.
4. Open a chat and select **✧ Custom theme** in the sidebar. Use **⏭** to advance to the next wallpaper.

Turning the theme off restores the default Codex interface and releases the wallpaper from memory. The launcher remembers the switch, wallpaper, colors and frames in `data\theme_config.json`. The next time you run **Codex Theme.exe**, it restores that state. Older settings without `enabled` default to on.

| Studio control | What it does |
| --- | --- |
| **Giao diện tùy chỉnh** | Turn the theme on or off at the top of Studio or press **Ctrl + Alt + T** while Codex is focused. |
| **+ Thêm thư mục** | Add a folder containing JPG, PNG, WebP, BMP or GIF images. To take an album with you, place it under `wallpapers` and restart. Keep the bundled `Cosmic` folder as a fallback. |
| **Tự pha màu theo ảnh** | Match the accent colors to the current wallpaper. Selecting a preset turns automatic colors off. |
| **Độ tối nền** | Adjust background dimming. |
| **Độ mờ nền tab khác** | Change how soft the background looks outside chat. |
| **Xuất JSON / Nhập JSON** | Export settings to `theme-export.json` in the app folder. Import merges available local albums, including folders outside `wallpapers`. If the selected album is missing, Studio keeps your current settings. Exported files can contain personal paths. |

**Trust and privacy** · This unsigned launcher uses your existing profile and requests a random loopback debugging port. Other programs on the same computer may access your Codex session. Only use on trusted PCs. Do not forward this port or disable OS protections. Close Codex fully to end the session. The theme does not replace app files, install a service or register a startup task.

### Troubleshooting and removal

- **After a Codex update** — The theme reconnects when local debugging becomes available and tries alternate UI selectors. If prompted, choose **Yes**, save your work and **Quit** from the tray within two minutes for a single relaunch. Choose **No** to keep the current session. The theme never closes Codex for you.
- **Diagnostics** — From the extracted folder, run `.\tools\codex-theme.exe status` to check the installed version and local connection. Run `.\tools\codex-theme.exe verify` with a conversation open to inspect the themed UI.
- **Local fixes** — Replace `engine/theme.css` or `selectors.json` with trusted copies while connected. The theme checks for changes every few seconds and includes built-in fallbacks. It never downloads patches automatically.
- **No theme** — If the sidebar shows **Tắt**, press **Ctrl + Alt + T** to turn the theme back on. If **✧ Custom theme** is missing, quit Codex fully, check Windows **App execution aliases** for `chatgpt-desktop.exe` and reopen via **Codex Theme.exe**. Only one theme daemon should be active.
- **Check the installation** — Open PowerShell in the extracted folder. Run `.\tools\codex-theme.exe check` offline, then `.\tools\codex-theme.exe verify` in a themed chat. Look for `"ok": true` and `"liveBlur": 0`.
- **Reset** — Close Codex and rename `data\theme_config.json`. The cache and diagnostics are local to `data`. Keep that folder and exported settings private.
- **End the session or remove** — The switch turns off the styling. Local debugging stays active so you can switch back on. To end the session, quit Codex fully and wait about 15 seconds. Use the original Codex icon to start normally. To uninstall, back up personal images and remove the extracted folder and any shortcut you created.
- **Update** — Extract the next version to a new folder and transfer your albums and backed-up settings. Keep the new `selectors.json`.

## SHA-256

Kiểm tra tệp ZIP trước khi giải nén. Run PowerShell in your download folder and compare the hash with the value below.

```powershell
(Get-FileHash -Algorithm SHA256 -LiteralPath '.\Codex-Custom-Theme-v0.1.0-windows-x64.zip').Hash
```

```text
F63F357D461D238AB7DCBAE37F2A45917FCE59A3645BDF25B97B1AEC86B0D99D
```

## Build from source

Windows x64 with Rust stable and its linker. For version information and DPI awareness, make `windres` (GNU) or `rc.exe` (MSVC) available when building. You can set `WINDRES` to the full GNU resource compiler path. From this directory in PowerShell, run the following commands. The GUI launcher runs the theme for this session only. Do not run the standalone daemon alongside it.

```powershell
cargo test --locked
if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
cargo build --locked --release
if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
Copy-Item -LiteralPath '.\target\release\codex-theme-portable.exe' -Destination '.\Codex Theme.exe' -Force
New-Item -ItemType Directory -Force -Path '.\tools' | Out-Null
Copy-Item -LiteralPath '.\target\release\codex-theme.exe' -Destination '.\tools\codex-theme.exe' -Force
.\tools\codex-theme.exe check
if ($LASTEXITCODE -ne 0) { throw 'Bundle check failed' }
```

The two included wallpapers are rendered by [examples/skies.rs](examples/skies.rs). To recreate them run `cargo run --locked --release --example skies` and look in `target/skies`. Rebuild after modifying JavaScript, Rust or the embedded defaults. Local CSS and selector overrides work without recompiling. Do not publish your working copy after using it. Attach a clean ZIP as the release asset.

## Credits

Community project, independent of OpenAI. Codex and ChatGPT are names of their respective products. The app and its icons are not included. The theme retains the [original MIT license](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) and [Rust library credits](docs/licenses/RUST-LIBRARY.html).
