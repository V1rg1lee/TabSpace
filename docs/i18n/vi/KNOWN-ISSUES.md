<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Các sự cố đã biết của phiên bản 0.6.1-alpha.5

Bản alpha này có ít người dùng và mới được thử trên **một máy tính** (Windows 11 bản dựng 26300, hai màn hình ở 120 và 96 dpi). Hãy nhớ [cách thoát](RECOVERY.md) và lưu công việc như thường lệ.

## Những vấn đề có thể gặp

|  |  |
|---|---|
| Chương trình chưa có chữ ký số | Trình cài đặt và TabSpace đều chưa có chứng chỉ. SmartScreen có thể cảnh báo ở lần chạy đầu tiên và tính năng Kiểm soát ứng dụng thông minh có thể chặn cả hai |
| Trình cài đặt | Đã kiểm thử tự động trên máy của GitHub (Windows Server 2025, một màn hình) và có một người thử thủ công trên Windows 11 |
| Windows 10, ARM và các bản dựng Windows 11 khác | Chưa thử |
| Nhiều màn hình | Chỉ 120 và 96 dpi. Những gì mới trong 0.6.1-alpha.4 và alpha.5 được thử trên một màn hình |
| Khởi động lại Windows thực tế rồi tạo lại nhóm | Đã thấy hoạt động một lần: các ứng dụng được mở sau khi khởi động lại và nhóm của chúng trở lại. Chưa thử lặp lại. Chưa thử cho TabSpace khởi động cùng Windows |
| Thu nhỏ nhóm | Hoạt động trong sử dụng hằng ngày trên một máy tính. Lần sửa gần nhất có khả năng đúng nhưng chưa chắc chắn |
| Windows cập nhật | Việc chuyển nhóm sang không gian khác phụ thuộc vào các thành phần Windows chưa có tài liệu công khai. Nếu các thành phần này thay đổi, việc chuyển nhóm sẽ ngừng hoạt động nhưng các thẻ vẫn dùng được |
| TabSpace và tiến trình giám sát dừng cùng lúc | Cửa sổ có thể nằm ngoài màn hình cho đến khi bạn chạy `restore-windows.cmd` hoặc khởi động lại TabSpace |
| Ngay sau khi mở menu Start | Nếu bạn bấm vào thẻ trong vòng một phần mười giây, menu có thể nhận cú bấm đó |
| Một bóng duy nhất (bật sẵn), thẻ giữ kích thước riêng | Mới thử với cửa sổ kiểm thử, trên một màn hình. Các thẻ không hiện sẽ chờ bên ngoài màn hình: nếu thanh tác vụ hoặc chính ứng dụng đóng thẻ tại đó, lần sau ứng dụng có thể mở ở nơi không nhìn thấy. Hãy đóng thẻ từ thanh thẻ |
| TabSpace gặp sự cố khi đang bật không gian riêng cho từng màn hình | Bài kiểm thử chỉ đạt 2 trên 5 lần, chưa rõ nguyên nhân, và chưa được chạy lại từ đó: cần có hai màn hình. Nếu một cửa sổ vẫn bị khuất, hãy làm theo [hướng dẫn khôi phục](RECOVERY.md) |
| Mở ứng dụng trong nhóm bằng `+` | Trong một lần kiểm thử, cửa sổ đã mở bên ngoài nhóm. Chưa rõ nguyên nhân |
| Thanh thẻ hiện chậm 0,2 giây | Chỉ gặp một lần, chưa rõ nguyên nhân |
| Đổi nhanh kích thước trong chế độ chia từ bốn ô trở lên | Nền thoáng hiện gần các đường phân cách (13% số khung hình với bốn ô, 32% với tám ô). Ứng dụng cập nhật hình ảnh chậm có thể hiện vùng trống |
| Tệp được thả lên thẻ của một thư mục | Chỉ thử với File Explorer trên một máy tính. Nếu không tìm thấy thư mục, không có gì xảy ra và các tệp vẫn ở nguyên chỗ cũ |
| Ô bên trong ô, chồng thẻ, điều kiện của quy tắc, cử chỉ nhiều chuyển động | Chỉ thử với các cửa sổ kiểm thử, trên một màn hình |
| Trò chơi toàn màn hình | TabSpace bỏ qua. Chưa thử với trò chơi có cơ chế chống gian lận |
| Trình duyệt toàn màn hình có không gian riêng | Chưa thử với Chrome, Edge hay Firefox. Đã thử với video trong VS Code |
| Trình tường thuật và các trình đọc màn hình khác | Thanh thẻ được đọc thành một đoạn văn bản duy nhất. Trong Mission Control, chỉ mục được chọn mới được đọc |

## Tính năng mặc định tắt

Các tính năng sau thay đổi cách Windows hoạt động hoặc chưa được thử nhiều. Chúng chỉ hoạt động khi bạn bật và [từng tính năng đều có cách tắt](RECOVERY.md#cách-trả-lại-quyền-điều-khiển-cho-windows).

- **Không gian theo màn hình** và **không gian riêng cho ứng dụng toàn màn hình** là các tính năng thử nghiệm. Windows không có sẵn các tính năng này nên TabSpace mô phỏng bằng cách đưa cửa sổ ra ngoài màn hình. Thanh tác vụ và Alt+Tab của Windows vẫn liệt kê mọi cửa sổ. Mới chỉ mô phỏng việc ngắt kết nối màn hình, chưa thử rút cáp thực tế.
- **Máy ảo** được nhận diện theo tên chương trình. **Chưa thử trên máy ảo thực tế dùng VirtualBox, VMware, Hyper-V hay trong phiên làm việc từ xa thực tế.**
- **Alt+Tab** do TabSpace xử lý và **mỗi nhóm một nút** trên thanh tác vụ.
- Góc, cạnh, cử chỉ, quy tắc tự động và khởi động cùng Windows.
- **Mỗi thẻ giữ kích thước riêng**.

## Bật sẵn dù chưa được thử nhiều

- **Bố cục khi trỏ vào nút Phóng to**: bố cục của Windows 11 còn mang tính thử nghiệm. Có thể chọn bố cục của TabSpace trong **Cài đặt** > **Giao diện**.
- **Chỉ giữ một bóng quanh nhóm**, **Thả tệp lên thẻ của một thư mục**: **Cài đặt** > **Nhóm**.

## Giới hạn có chủ đích

- **Ứng dụng chạy với quyền quản trị viên**: Windows không cho phép TabSpace di chuyển cửa sổ của các ứng dụng này nên TabSpace bỏ qua chúng.
- Snap Assist của Windows cũng đề xuất các thẻ khác trong nhóm.
- Vùng làm việc không phân biệt được hai cửa sổ của cùng một trình duyệt. TabSpace báo điều này trước khi thực hiện.

## Ngôn ngữ

Giao diện có tiếng Anh và hai mươi bản dịch. Các bản dịch đã được kiểm tra tự động và xem trên một máy tính nhưng **chưa có người bản ngữ nào đọc lại**. [Rất mong bạn góp ý chỉnh sửa](../../../TRANSLATING.md). Tên phím vẫn bằng tiếng Anh. Với tiếng Ả Rập, giao diện được bố trí từ phải sang trái; mới chỉ thử với các cửa sổ kiểm thử, chưa thử với bàn phím tiếng Ả Rập.

## Xem thêm

[Khả năng tương thích theo ứng dụng](../../COMPATIBILITY.md) · [Trạng thái và ưu tiên](../../STATUS.md) · [Số liệu đo](../../BENCHMARKS.md)
