<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Hướng dẫn nhanh

Từ lúc tải xuống đến khi tạo nhóm đầu tiên chỉ mất mười phút. Bạn không cần biết lập trình.

## Yêu cầu

- **Windows 11 64 bit** trên bộ xử lý Intel hoặc AMD. Chưa thử trên Windows 10 hay ARM.
- Không cần gì thêm, kể cả quyền quản trị viên, gói Visual C++ hay tài khoản.

TabSpace là **bản alpha mới thử trên một máy tính**. Hãy lưu công việc trước khi dùng thử và đọc [các sự cố đã biết](KNOWN-ISSUES.md).

## 1. Tải xuống

1. Mở [trang phát hành](https://github.com/V1rg1lee/TabSpace/releases). Đây là nơi duy nhất dự án công bố các tệp tải xuống. Tải `SHA256SUMS.txt` và một trong hai tệp sau. Cả hai chứa cùng bộ chương trình.
   - `TabSpace-<version>-win-x64-setup.exe` là **trình cài đặt**, phù hợp với hầu hết mọi người.
   - `TabSpace-<version>-win-x64-portable.zip` là **bản di động**, không cần cài đặt. [Nên chọn bản nào?](INSTALL.md)
2. **Kiểm tra tệp.** Trong thư mục chứa tệp, bấm chuột phải vào chỗ trống, chọn **Mở trong Terminal** rồi chạy lệnh sau:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Kết quả phải khớp với giá trị trong `SHA256SUMS.txt`, không phân biệt chữ hoa hay chữ thường. Nếu không khớp, hãy xóa tệp đã tải.
3. Chỉ với bản di động, bấm chuột phải vào tệp nén, chọn **Giải nén tất cả…** rồi chọn thư mục của bạn, chẳng hạn như `Documents\TabSpace`. Tránh dùng `Program Files` vì TabSpace lưu cài đặt bên cạnh chương trình.

## 2. Khởi động

- **Trình cài đặt**. Bấm đúp vào tệp và làm theo hướng dẫn. Nếu chưa chắc nên chọn gì, hãy giữ **Tiêu chuẩn (khuyên dùng)**. Bạn có thể thay đổi mọi tùy chọn sau này.
- **Bản di động**. Bấm đúp vào `tabspace.exe` trong thư mục đã giải nén.

Một biểu tượng sẽ xuất hiện cạnh đồng hồ. Nếu không thấy, hãy bấm mũi tên `^` rồi kéo biểu tượng ra ngoài để luôn nhìn thấy.

**Windows có thể cảnh báo không xác định được nhà phát hành** vì chương trình chưa có chữ ký số. Nếu kết quả kiểm tra ở trên khớp, hãy chọn **Thông tin thêm** rồi **Vẫn chạy**. Nếu máy tính chặn chương trình và không cho bạn lựa chọn do tính năng Kiểm soát ứng dụng thông minh hoặc chính sách công ty, bạn sẽ không dùng được TabSpace trên máy đó. Đừng tắt các biện pháp bảo vệ của Windows.

## 3. Nhớ cách thoát

| Mục đích | Cách làm |
|---|---|
| Đưa mọi cửa sổ về chỗ cũ và thoát | Nhấn **`Ctrl+Alt+Shift+Q`** hoặc mở menu của biểu tượng và chọn **Khôi phục tất cả và thoát** |
| Làm tương tự khi không có gì phản hồi | Vào menu Start > **Khôi phục cửa sổ của tôi (TabSpace)** hoặc chạy `restore-windows.cmd` bên cạnh `tabspace.exe` |

Trong cả hai trường hợp, các ứng dụng vẫn mở. Xem thêm [Khôi phục](RECOVERY.md).

## 4. Tạo nhóm

1. Mở hai hoặc ba cửa sổ, chẳng hạn như trình duyệt, thư mục và tài liệu văn bản.
2. Nhấn **`Ctrl+Alt+G`**. Dùng phím mũi tên và Space để chọn cửa sổ rồi nhấn Enter.
3. Một thanh thẻ xuất hiện phía trên các cửa sổ, mỗi cửa sổ một thẻ. Bấm vào thẻ hoặc dùng `Ctrl+Alt+→` và `Ctrl+Alt+←`.

Kéo thanh thẻ để di chuyển tất cả cửa sổ trong nhóm cùng lúc. Sau đó, hãy thử các thao tác sau.

| Mục đích | Cách làm |
|---|---|
| Thêm cửa sổ | Kéo cửa sổ bằng thanh tiêu đề rồi thả lên thanh thẻ |
| Tách cửa sổ | Kéo thẻ ra khỏi thanh thẻ |
| Xem hai cửa sổ cùng lúc | Kéo thẻ vào gần một cạnh của chính cửa sổ đó, chờ vùng này chuyển sang màu xanh dương rồi thả để bật [chế độ chia ô](../../LAYOUTS.md) |
| Xem thêm tùy chọn | Bấm chuột phải vào thẻ |

![Thả cửa sổ dòng lệnh lên thanh thẻ của nhóm. Khung nhỏ cho biết vị trí sẽ chèn](../../images/real-tabs.png)

## 5. Xem toàn cảnh

Nhấn **`Ctrl+Alt+M`** để mở Mission Control. Các không gian nằm ở trên, nhóm và cửa sổ tương ứng nằm bên dưới. Bấm vào một mục để chuyển đến đó, kéo để đưa mục sang không gian khác, gõ để tìm kiếm, nhấn `Escape` để đóng.

| Phím |  |
|---|---|
| `Ctrl+Alt+P` | Bảng lệnh. Gõ việc bạn muốn làm |
| `Ctrl+Alt+S` | Bộ chuyển đổi. Liệt kê nhóm và cửa sổ, bắt đầu từ mục vừa dùng |

Trong menu của biểu tượng, chọn **Cài đặt** > **Phím tắt** để thay đổi tổ hợp phím bất kỳ hoặc **Cài đặt** > **Chung** > **Ngôn ngữ** để đổi ngôn ngữ.

## Tính năng mặc định tắt

Trong menu của biểu tượng > **Cài đặt**, bạn có thể bật `Alt+Tab` theo nhóm, mỗi nhóm một nút trên thanh tác vụ, góc, cạnh và cử chỉ, quy tắc tự động, không gian riêng cho từng màn hình, không gian cho ứng dụng toàn màn hình và khởi động cùng Windows. [Tác dụng và giới hạn của từng tính năng](KNOWN-ISSUES.md#tính-năng-mặc-định-tắt)

## Gỡ cài đặt

- **Bản đã cài đặt**. Trong Windows, vào **Cài đặt > Ứng dụng > Ứng dụng đã cài đặt > TabSpace > Gỡ cài đặt**. Bạn sẽ được hỏi có muốn xóa cả cài đặt không.
- **Bản di động**. Nếu đã bật **Cài đặt** > **Chung** > **Khởi động cùng Windows**, hãy tắt, nhấn `Ctrl+Alt+Shift+Q` để thoát rồi xóa thư mục. Cài đặt và vùng làm việc nằm trong thư mục con `state`. Hãy giữ một bản sao nếu bạn có thể dùng lại sau này.

[Xem thêm](INSTALL.md#gỡ-cài-đặt)

## Khi gặp sự cố

Nếu không thấy cửa sổ, hãy đọc [Khôi phục](RECOVERY.md) rồi [báo sự cố](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Cho biết thao tác cuối cùng, phiên bản (trong tên tệp) và những gì bạn thấy. Đừng gửi ảnh chụp màn hình có thông tin cá nhân hay tiêu đề tài liệu.

Tiếp theo: [Hướng dẫn sử dụng](USER_GUIDE.md)
