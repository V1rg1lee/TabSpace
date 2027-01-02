<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Khôi phục

Để hiện một thẻ, TabSpace di chuyển các cửa sổ khác trong nhóm ra ngay ngoài vùng hiển thị của các màn hình. Chúng vẫn là cửa sổ bình thường của các ứng dụng. Các ứng dụng vẫn chạy nếu TabSpace dừng. Tuy nhiên, bạn sẽ không thấy cửa sổ nằm ngoài màn hình cho đến khi đưa nó trở lại. TabSpace tự làm việc này khi thoát. Nếu TabSpace gặp sự cố, một tiến trình thứ hai gọi là tiến trình giám sát sẽ làm thay. Nếu bạn vẫn không thấy cửa sổ, hãy làm theo hướng dẫn dưới đây.

## Thử lần lượt theo thứ tự sau

|  | Thao tác | Kết quả |
|---|---|---|
| 1 | Nhấn **`Ctrl+Alt+Shift+Q`** | Mọi cửa sổ về chỗ cũ và TabSpace thoát |
| 2 | Biểu tượng cạnh đồng hồ > **Khôi phục tất cả và thoát** | Như trên |
| 3 | Nếu đã cài TabSpace, vào menu Start > **Khôi phục cửa sổ của tôi (TabSpace)**. Bạn cũng có thể bấm đúp vào **`restore-windows.cmd`** trong thư mục chương trình hoặc chạy `.\tabspace.exe restore` | Thực hiện cùng thao tác từ bên ngoài. Nếu TabSpace đã dừng hoặc không phản hồi trong ba giây, các cửa sổ sẽ được đưa về chỗ cũ dựa trên nhật ký khôi phục |
| 4 | Kết thúc `tabspace.exe` trong Trình quản lý tác vụ (`Ctrl+Shift+Esc`) | Tiến trình giám sát đưa các cửa sổ về chỗ cũ trong vài giây |
| 5 | Khởi động lại `tabspace.exe` rồi thoát | Khi khởi động, TabSpace đưa các cửa sổ còn nằm ngoài màn hình sau sự cố về chỗ cũ |

Nếu chỉ thiếu cửa sổ của các không gian khác trên một màn hình, hãy mở menu của biểu tượng và chọn **Hiện cửa sổ ở mọi không gian**. TabSpace vẫn chạy.

## Nếu vẫn không thấy cửa sổ

Bạn có thể dùng trực tiếp các chức năng của Windows mà không cần TabSpace.

1. Dùng `Alt+Tab` để chuyển đến cửa sổ hoặc bấm vào nút tương ứng trên thanh tác vụ.
2. Nhấn `Win+Shift+←` hoặc `Win+Shift+→` để chuyển cửa sổ hiện hoạt sang màn hình khác. Nhấn `Win+↑` để phóng to cửa sổ.
3. Nhấn `Win+Tab` để kiểm tra xem cửa sổ có ở màn hình nền khác không.

Nếu ứng dụng tự đóng, bạn sẽ không còn thấy ứng dụng trên thanh tác vụ. TabSpace chỉ đóng cửa sổ khi bạn yêu cầu.

## Sau khi khởi động lại máy tính

Như thường lệ, các cửa sổ cũ không còn nữa. Khi bạn mở lại các ứng dụng cũ, các nhóm sẽ được tạo lại. Để tránh việc này, đặt `regroup = no` trong `state\settings.txt`.

## Khi trình cài đặt hoặc gỡ cài đặt dừng lại

Không có gì thay đổi cho đến khi TabSpace đã thoát và mọi cửa sổ đã về chỗ cũ. Thông báo sẽ cho biết điều kiện nào chưa được đáp ứng.

1. **TabSpace vẫn đang chạy**. Làm theo các bước 1, 2 và 4 ở trên rồi thử lại.
2. **Một số cửa sổ có thể chưa về chỗ cũ**. Làm theo bước 3 hoặc 5 rồi thử lại. Nếu thông báo vẫn xuất hiện, kiểm tra các cửa sổ như hướng dẫn ở trên. Nếu đã thấy đủ, hãy đổi tên `state\journal.txt` rồi thử lại.

Đừng xóa thư mục TabSpace khi còn cửa sổ nằm ngoài màn hình. Thư mục này chứa các tệp cần để đưa cửa sổ trở lại.

## Khi cài đặt khiến TabSpace không khởi động được

1. Thoát TabSpace.
2. Đổi tên thư mục `state` bên cạnh `tabspace.exe`. Ở lần khởi động tiếp theo, TabSpace sẽ tạo thư mục mới với cài đặt mặc định.
3. Thư mục cũ vẫn chứa nhóm, quy tắc và vùng làm việc (`state\profiles`). Hãy sao chép những gì bạn cần sang thư mục mới.

TabSpace bỏ qua các dòng bị lỗi trong tệp cài đặt hoặc tệp ngôn ngữ và vẫn khởi động được.

## Cách trả lại quyền điều khiển cho Windows

| Tùy chọn mặc định tắt | Cách tắt |
|---|---|
| Alt+Tab mở bộ chuyển đổi, nhóm trên thanh tác vụ | Biểu tượng > **Cài đặt** > **Bộ chuyển đổi và Windows** > **Trả lại quyền điều khiển cho Windows** |
| Mỗi màn hình có không gian riêng | Biểu tượng > **Cài đặt** > **Không gian** |
| Góc, cạnh và cử chỉ | Biểu tượng > **Cài đặt** > **Góc, cạnh và cử chỉ** |
| Khởi động cùng Windows | Biểu tượng > **Cài đặt** > **Chung** > **Khởi động cùng Windows** |

## Báo sự cố

[Tạo báo cáo sự cố](https://github.com/V1rg1lee/TabSpace/issues/new/choose) và ghi rõ thao tác cuối cùng và phiên bản đang dùng. Tệp `state\diagnostic.log` rất hữu ích vì có tên chương trình, vị trí và thời điểm, không chứa tiêu đề cửa sổ. **Hãy đọc tệp trước khi gửi** và đừng gửi các nội dung khác trong thư mục `state`.

## Các trường hợp đã kiểm thử

Các thử nghiệm được thực hiện trên một máy tính với cửa sổ tạo riêng cho mục đích này. Các tình huống gồm buộc chương trình dừng khi đang kéo, chuyển màn hình nền, dùng chế độ toàn màn hình hoặc khôi phục vùng làm việc, kết thúc lần lượt cả hai tiến trình, mô phỏng ngắt kết nối màn hình và dùng nhật ký bị hỏng. Nếu TabSpace **và** tiến trình giám sát dừng đúng cùng một lúc, các cửa sổ chỉ trở lại khi bạn thực hiện bước 3 hoặc 5.
