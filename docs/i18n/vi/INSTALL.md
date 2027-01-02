<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Cài đặt, cập nhật và gỡ cài đặt

Cả hai phiên bản đều chứa hai chương trình giống nhau và chạy trên Windows 11 64 bit mà không cần quyền quản trị viên.

|  | Trình cài đặt | Bản di động |
|---|---|---|
| Tệp | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Phù hợp với | Hầu hết mọi người | Dùng trên USB, dùng thử hoặc dùng trên máy tính không cho phép cài đặt |
| Thư mục | `%LocalAppData%\Programs\TabSpace` hoặc thư mục bạn chọn | Thư mục bạn giải nén vào |
| Lối tắt và khởi động cùng Windows | Chọn trong khi cài đặt | Bật khởi động cùng Windows trong **Cài đặt** > **Chung** của TabSpace |
| Cài đặt | Trong thư mục `state` bên cạnh chương trình | Giống bản đã cài đặt |
| Cập nhật | Chạy trình cài đặt phiên bản mới | Thay các tệp, giữ lại `state` |
| Gỡ bỏ | **Cài đặt > Ứng dụng > Ứng dụng đã cài đặt** | Xóa thư mục |

Cả hai bản đều chưa có chữ ký số nên Windows có thể cảnh báo không xác định được nhà phát hành. [Cách xử lý](QUICKSTART.md#2-khởi-động). Đừng tắt các biện pháp bảo vệ của Windows.

## Trình cài đặt

Trước tiên, chọn ngôn ngữ của trình cài đặt. Bạn sẽ chọn ngôn ngữ của TabSpace ở một trang sau.

Chọn thư mục, sau đó chọn cấu hình ban đầu.

- **Tiêu chuẩn (khuyên dùng)**. Thẻ, chế độ chia ô, Mission Control và phím tắt. `Alt+Tab` và thanh tác vụ vẫn hoạt động theo Windows.
- **Nâng cao**. Ngoài các tính năng tiêu chuẩn, `Alt+Tab` hiện các nhóm của bạn và mỗi nhóm có một nút trên thanh tác vụ.

![Trang chọn cấu hình ban đầu trong trình cài đặt](../../images/installer.png)

Ở trang tiếp theo, bạn có thể chọn riêng từng mục gồm lối tắt, khởi động cùng Windows, `Alt+Tab`, thanh tác vụ và tính năng thử nghiệm [Không gian theo màn hình](../../SCREEN-SPACES.md) mặc định tắt ở cả hai cấu hình. Bạn có thể thay đổi tất cả trong **Cài đặt** của TabSpace sau này. Tùy chọn [Không gian riêng cho ứng dụng toàn màn hình](../../SCREEN-SPACES.md) không có ở đây vì bạn cần chọn danh sách ứng dụng trong TabSpace.

Trình cài đặt không thêm dịch vụ hay trình điều khiển, không cài gì cho người dùng khác trên máy và không yêu cầu khởi động lại.

## Cập nhật

Chạy trình cài đặt của phiên bản mới. Thư mục, cài đặt, nhóm, vùng làm việc, ngôn ngữ và các tùy chọn đều được giữ nguyên mà không hỏi lại. Mỗi lần cập nhật, bạn chỉ cần chọn ngôn ngữ của trình cài đặt.

Nếu đang chạy, TabSpace sẽ đưa mọi cửa sổ về chỗ cũ rồi thoát, như khi bạn nhấn `Ctrl+Alt+Shift+Q`. Trình cài đặt kiểm tra xem thao tác này đã thành công chưa. Nếu chưa, **không có gì thay đổi**. Trình cài đặt không bao giờ buộc TabSpace thoát. Các nhóm sẽ được tạo lại vào lần khởi động sau.

## Gỡ cài đặt

Vào **Cài đặt > Ứng dụng > Ứng dụng đã cài đặt > TabSpace > Gỡ cài đặt**. TabSpace đưa mọi cửa sổ về chỗ cũ rồi thoát. Nếu có khả năng cửa sổ vẫn nằm ngoài màn hình, quá trình gỡ cài đặt sẽ dừng và giữ lại các tệp cần thiết để đưa cửa sổ trở lại. Xem [Khôi phục](RECOVERY.md).

Cài đặt, nhóm và vùng làm việc vẫn được giữ lại trừ khi bạn yêu cầu xóa. Nếu cài lại vào cùng thư mục, bạn sẽ thấy các mục này. TabSpace không bao giờ xóa tệp do chương trình khác tạo.

## Dùng cả hai bản trên cùng một máy

Mỗi lần chỉ chạy được một bản TabSpace, bất kể phiên bản nào. Khi bạn khởi động bản thứ hai, bản thứ nhất sẽ mở danh sách các cửa sổ có thể gộp nhóm.

Trình cài đặt giữ nguyên vị trí và cài đặt của bản di động, không cho phép cài đè lên bản đó. Để chuyển cài đặt, hãy thoát TabSpace rồi sao chép **thư mục `state`** của bản di động vào thư mục của bản đã cài đặt. Bật **Khởi động cùng Windows** trong bản bạn muốn dùng vì Windows chỉ lưu một mục khởi động chung cho cả hai.

## Cài đặt tự động

| Tùy chọn của trình cài đặt | Tác dụng |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Cài đặt mà không hiện cửa sổ. Mã 0 nghĩa là thành công, mã khác nghĩa là chưa thay đổi gì |
| `/DIR="C:\My folder"` | Thư mục đích |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Chỉ bật những tùy chọn này khi cài đặt lần đầu |
| `/LANG=en` | Ngôn ngữ |
| `/LOG="file"` | Ghi nhật ký thao tác. Nhật ký chứa đường dẫn trên máy tính của bạn |

Trình gỡ cài đặt `unins000.exe` trong thư mục TabSpace cũng nhận tùy chọn đầu tiên và cuối cùng, cùng với `/REMOVESETTINGS=yes`.
