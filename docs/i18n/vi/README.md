<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/vi-dark.svg">
  <img src="../../images/readme/vi-light.svg" width="100%" alt="TabSpace — Thẻ cho ứng dụng Windows của bạn.">
</picture></p>

<p align="center"><strong>Gom nhiều ứng dụng vào một thanh thẻ, chia đôi khung nhìn và di chuyển các cửa sổ cùng nhau.</strong><br>
Miễn phí và mã nguồn mở · Windows 11 x64 · Không cần quyền quản trị hay tài khoản. Không thu thập dữ liệu đo từ xa.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/vi-exe.svg" alt="Tải bộ cài đặt (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/vi-zip.svg" alt="Tải bản di động (.zip)"></a>
</p>

<p align="center"><strong>Bản alpha · Tệp chưa có chữ ký số</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Ghi chú phát hành (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#yêu-cầu"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Viết bằng Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Bạn thích TabSpace? Hãy tặng dự án một sao trên GitHub để ủng hộ việc phát triển.</p>

---

<p align="center"><a href="#bạn-có-thể-làm-gì">Tính năng</a> · <a href="#tải-tabspace">Tải xuống</a> · <a href="QUICKSTART.md">Hướng dẫn nhanh</a> · <a href="USER_GUIDE.md">Hướng dẫn sử dụng</a> · <a href="KNOWN-ISSUES.md">Sự cố đã biết</a> · <a href="#đọc-thêm">Tất cả hướng dẫn</a></p>

<details>
<summary>🌐 Đọc bằng 21 ngôn ngữ</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · Tiếng Việt · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Xem toàn bộ bản trình diễn — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Xem toàn bộ bản trình diễn</strong></a> · <em>Phần giới thiệu bằng hoạt hình, có âm thanh.</em></p>

Mở mười cửa sổ mà cửa sổ cần dùng lại luôn bị che khuất? TabSpace gom các cửa sổ bạn hay dùng cùng nhau vào một thanh thẻ, **kể cả khi chúng thuộc các ứng dụng khác nhau**. Bạn có thể di chuyển, đổi kích thước và chuyển cả trình soạn thảo, cửa sổ dòng lệnh và tài liệu hướng dẫn sang không gian khác cùng lúc. Tìm từng cửa sổ theo tên hoặc xem tất cả trên một màn hình.

- **Cửa sổ vẫn hoạt động bình thường.** TabSpace không chèn mã vào cửa sổ, không gắn vào chương trình khác và không chạy với quyền quản trị viên. Khi bạn thoát TabSpace, các cửa sổ trở về chỗ cũ.
- **Ít tốn tài nguyên.** Một chương trình viết bằng Rust, dung lượng 2 MB, dùng khoảng 7 MB bộ nhớ riêng với một nhóm. Khi để yên, mức hoạt động thấp đến mức không đo được. [Số liệu](#mức-sử-dụng-tài-nguyên).
- **Mọi thứ đều ở trên máy bạn.** Không cần quyền quản trị viên hay tài khoản. Không có mã kết nối mạng, không thu thập dữ liệu sử dụng. Bản di động không cần cài đặt.

> **Bản alpha.** Mới thử trên một máy tính. Trước hết hãy nhớ cách thoát. Nhấn **`Ctrl+Alt+Shift+Q`** để đưa mọi cửa sổ về chỗ cũ và thoát TabSpace.
> Sau đó, hãy đọc [các sự cố đã biết](KNOWN-ISSUES.md).

## Tải TabSpace

Cần Windows 11 64 bit. Không cần quyền quản trị viên hay thành phần bổ sung.

Tại [trang phát hành](https://github.com/V1rg1lee/TabSpace/releases), tải một trong hai tệp sau. Cả hai chứa cùng bộ chương trình.

- **Trình cài đặt** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` chỉ cài cho tài khoản của bạn. Bạn có thể chọn lối tắt và các tùy chọn khác, cập nhật mà vẫn giữ cài đặt và gỡ bỏ hoàn toàn.
- **Bản di động** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`. Giải nén vào thư mục của bạn rồi chạy `tabspace.exe`.

Cả hai tệp đều chưa có chữ ký số nên Windows có thể cảnh báo không xác định được nhà phát hành. [Hướng dẫn nhanh](QUICKSTART.md) trình bày từng bước, kể cả cách kiểm tra tệp. [Chọn phiên bản, cập nhật và gỡ cài đặt](INSTALL.md)

**Biên dịch từ mã nguồn.** Sau khi có Git, Rust 1.88 trở lên và bộ công cụ C++ của Visual Studio, hãy chạy các lệnh sau:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Một biểu tượng sẽ xuất hiện cạnh đồng hồ.

## Bạn có thể làm gì

### Gộp các ứng dụng thành thẻ

Nhấn `Ctrl+Alt+G` để gom các cửa sổ vào một thanh thẻ. Thả cửa sổ lên thanh để thêm vào nhóm, kéo thẻ ra ngoài để tách khỏi nhóm. Bạn có thể ghim, đặt tên, tô màu và sắp xếp thẻ, dừng con trỏ trên thẻ để xem trước hoặc chọn nhiều thẻ để di chuyển cùng lúc. TabSpace bỏ qua ứng dụng chạy với quyền quản trị viên. [Thẻ](../../TABS.md)

![Thả cửa sổ dòng lệnh lên thanh thẻ của nhóm có trình soạn thảo và lịch sử. Một khung nhỏ cho biết vị trí sẽ chèn](../../images/real-tabs.png)

### Chế độ chia ô

Xem cùng lúc từ hai đến tám thẻ trong một nhóm, đặt cạnh nhau, xếp trên dưới hoặc theo ô bên trong ô. Kéo đường phân cách để đổi kích thước các ô. Bạn vẫn có thể di chuyển cả nhóm cùng lúc. [Chế độ chia ô](../../LAYOUTS.md)

![Trình soạn thảo và cửa sổ dòng lệnh nằm cạnh nhau dưới cùng một thanh thẻ](../../images/real-split.png)

### Mission Control

Nhấn `Ctrl+Alt+M` để xem trực tiếp mọi không gian, nhóm và cửa sổ trên một màn hình. Gõ để tìm kiếm, kéo nhóm để chuyển sang không gian khác. [Các tính năng của Mission Control](USER_GUIDE.md#mission-control)

| Tất cả trên một màn hình | Chuyển giữa các không gian |
|---|---|
| ![Mission Control với các không gian ở trên, một nhóm và một cửa sổ ở dưới](../../images/real-mission.png) | ![Kéo cửa sổ sang không gian khác, có khung nhỏ chỉ vị trí đích](../../images/real-mission-drag.png) |

### Không gian riêng cho từng màn hình

Windows chuyển màn hình nền trên tất cả màn hình cùng lúc. Với tùy chọn này, **bạn có thể chuyển không gian trên một màn hình mà vẫn giữ nguyên màn hình kia**. Đây là tính năng thử nghiệm, mặc định tắt. [Hướng dẫn và giới hạn](../../SCREEN-SPACES.md)

![Màn hình chính đã chuyển sang không gian “Research”, màn hình thứ hai vẫn giữ nguyên](../../images/real-screens.png)

|  | Màn hình nền của Windows | Không gian theo màn hình |
|---|---|---|
| Do ai tạo | Windows tạo, TabSpace chuyển nhóm giữa các màn hình nền | TabSpace tạo thêm bên cạnh các màn hình nền của Windows |
| Cách chuyển | Tất cả màn hình cùng lúc | Từng màn hình hoặc tất cả cùng lúc nếu bạn liên kết chúng |
| Thao tác | Vuốt bốn ngón, `Win+Ctrl+arrows`, Chế độ xem tác vụ | Mission Control, bảng lệnh, phím tắt hoặc cử chỉ bạn chọn |
| Thanh tác vụ và Alt+Tab của Windows | Liệt kê cửa sổ trên màn hình nền hiện tại | Liệt kê mọi cửa sổ. Chọn cửa sổ để đến không gian tương ứng |

### Vùng làm việc

Đặt tên và lưu các nhóm, vị trí và bố cục của một dự án để khôi phục vào hôm khác. TabSpace cho bạn xem trước những gì sẽ di chuyển, chỉ mở ứng dụng còn thiếu khi bạn yêu cầu và không đóng gì cả. Bạn có thể hoàn tác. [Vùng làm việc](../../WORKSPACES.md)

![Xem trước kết quả khôi phục khi chưa có cửa sổ nào di chuyển](../../images/real-workspace.png)

### Điều khiển bằng bàn phím

Dùng `Ctrl+Alt+P` để tìm lệnh, thẻ, nhóm, không gian và vùng làm việc theo tên. Nhấn `Ctrl+Alt+S` để chuyển giữa các nhóm và cửa sổ. Bạn có thể thay đổi mọi phím tắt và dùng [dòng lệnh](../../CLI.md) trong tập lệnh. [Lệnh](../../COMMANDS.md)

| Bảng lệnh | Phím tắt |
|---|---|
| ![Tìm vùng làm việc đã lưu theo tên trong bảng lệnh](../../images/real-palette.png) | ![Trang cho phép thay đổi mọi phím tắt](../../images/shortcuts-light.png) |

### Tính năng tùy chọn

Các tính năng sau mặc định tắt. Mỗi tính năng đều có nút để trở về trạng thái cũ.

- **`Alt+Tab` theo nhóm** và **mỗi nhóm một nút trên thanh tác vụ**. [Hướng dẫn](../../INTEGRATION.md)
- **Góc và cạnh màn hình, cử chỉ chuột**. [Thao tác điều khiển](../../INPUTS.md), [bàn di chuột](../../GESTURES.md)
- **Quy tắc** cho cửa sổ mới, ví dụ “Thêm cửa sổ dòng lệnh vào nhóm *Development*”. [Quy tắc](../../WORKSPACES.md)
- **Không gian riêng cho ứng dụng toàn màn hình**, được thiết kế để dùng cả với máy ảo. **Chưa thử với máy ảo thực tế**, mới chỉ mô phỏng. [Chi tiết](../../VIRTUAL-MACHINES.md)

## Bốn khái niệm

|  |  |
|---|---|
| **Thẻ** | Một cửa sổ được biểu diễn trên thanh thẻ |
| **Nhóm** | Các cửa sổ dùng chung một thanh thẻ và di chuyển cùng nhau |
| **Không gian** | Nơi chứa các nhóm và cửa sổ, có thể là màn hình nền của Windows hoặc [không gian riêng của một màn hình](../../SCREEN-SPACES.md) |
| **Vùng làm việc** | Tệp lưu cách sắp xếp dưới một tên để khôi phục sau này. Các cửa sổ vẫn nằm trong không gian tương ứng |

## Khi gặp sự cố

Để hiện một thẻ, TabSpace đặt các cửa sổ khác trong nhóm **ngay bên ngoài vùng hiển thị của các màn hình**. TabSpace không đóng, thu nhỏ hay ẩn các cửa sổ đó. Vì vậy bạn cần biết cách đưa chúng trở lại.

|  |  |
|---|---|
| Bạn thoát hoặc nhấn `Ctrl+Alt+Shift+Q` | Mọi cửa sổ trở về chỗ cũ |
| TabSpace gặp sự cố và ngừng chạy | Một tiến trình thứ hai, gọi là tiến trình giám sát, đưa các cửa sổ về chỗ cũ trong vài giây |
| Cả hai dừng cùng lúc | Các cửa sổ có thể nằm ngoài màn hình **cho đến khi** bạn bấm đúp vào `restore-windows.cmd` hoặc khởi động lại TabSpace |

Các trường hợp này đã được thử trên một máy tính với cửa sổ tạo riêng để kiểm thử. Không chương trình nào có thể bảo đảm hơn thế. Hãy lưu công việc như thường lệ. [Từng bước khôi phục](RECOVERY.md)

## Mức sử dụng tài nguyên

Một nhóm gồm ba cửa sổ trên một máy tính, ngày 28 tháng 12 năm 2026. Chạy luân phiên, mỗi chương trình hai lần.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Bộ nhớ riêng | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Từ lúc bấm thẻ đến khi cửa sổ được kích hoạt, trung vị | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Từ lúc bấm thẻ đến khi hình ảnh trên màn hình thay đổi, trung vị | 45,7 / 45,7 ms | 177 / 175 ms |
| Khoảng cách giữa các ô khi kéo thanh tiêu đề của một ô trong chế độ chia ô, phân vị thứ 95 | 22 / 22 px | **14 / 14 px** |

Hãy thận trọng khi đọc các số liệu này vì chúng được đo trên phiên bản cũ. Bản 0.6.1-alpha.5 [chỉ được so sánh với phiên bản ngay trước](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), trên các màn hình khác (6,9 MB, thời gian cập nhật hình ảnh là 62,1 ms). [WindowTabs](https://github.com/leafOfTree/WindowTabs) có những tính năng mà TabSpace chưa có và số liệu bộ nhớ bao gồm cả môi trường chạy .NET. Máy tính khác sẽ cho kết quả khác. [Phương pháp và toàn bộ kết quả](../../BENCHMARKS.md)

## Đọc thêm

| Sử dụng TabSpace |  |
|---|---|
| Bắt đầu | [Hướng dẫn nhanh](QUICKSTART.md) · [Cài đặt, cập nhật và gỡ cài đặt](INSTALL.md) · [Hướng dẫn sử dụng](USER_GUIDE.md) · [Khôi phục](RECOVERY.md) · [Sự cố đã biết](KNOWN-ISSUES.md) |
| Sắp xếp | [Thẻ](../../TABS.md) · [Chế độ chia ô](../../LAYOUTS.md) · [Vùng làm việc và quy tắc](../../WORKSPACES.md) · [Không gian theo màn hình](../../SCREEN-SPACES.md) · [Máy ảo](../../VIRTUAL-MACHINES.md) |
| Điều khiển | [Lệnh](../../COMMANDS.md) · [Phím tắt, góc và cạnh](../../INPUTS.md) · [Bàn di chuột](../../GESTURES.md) · [Bộ chuyển đổi, Alt+Tab và thanh tác vụ](../../INTEGRATION.md) · [Dòng lệnh](../../CLI.md) |

| Về dự án |  |
|---|---|
| Tình hình hiện tại | [Trạng thái](../../STATUS.md) · [Khả năng tương thích](../../COMPATIBILITY.md) · [Số liệu đo](../../BENCHMARKS.md) · [Đã sẵn sàng cho bản alpha chưa?](../../READINESS.md) |
| Bên trong | [Kiến trúc](../../../ARCHITECTURE.md) · [Định dạng vùng làm việc](../../PROFILES.md) |
| Quá trình phát triển | [Lộ trình](../../../ROADMAP.md) · [Nhật ký thay đổi](../../../CHANGELOG.md) |

## Tham gia

[Một sao trên GitHub cũng giúp nhiều người biết đến TabSpace hơn.](https://github.com/V1rg1lee/TabSpace)

[Báo lỗi hoặc góp ý](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Đóng góp, biên dịch và kiểm thử](../../../CONTRIBUTING.md) · [Báo sự cố bảo mật](../../../SECURITY.md)

**Tham gia dịch.** Giao diện gốc dùng tiếng Anh. Mỗi ngôn ngữ khác chỉ cần thêm một tệp văn bản, không cần biên dịch lại. [Cách dịch](../../../TRANSLATING.md)

## Giấy phép

Giấy phép [MIT](../../../LICENSE) cho phép tự do sử dụng, chỉnh sửa và chia sẻ miễn là giữ lại thông báo bản quyền. Không có bảo hành. Xem [thông báo](../../../THIRD-PARTY-NOTICES.txt) về các thành phần của bên thứ ba trong tệp thực thi.
