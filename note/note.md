| Thành phần | Công dụng | Nhóm |
|---|---|---|
| Command palette / quick open | Gõ để tìm lệnh, tìm file | Render (khung), Module (lệnh) |
| Phím tắt | Gắn phím vào command, dùng chung với palette và menu | Module (mặc định), SQL (người dùng đổi) |
| Context và focus (`when`) | Bật/tắt menu, phím tắt theo ngữ cảnh | Render |
| Dialog / modal | Xác nhận xoá, hỏi lưu file | Render (khung), Module (nội dung) |
| Thông báo và tiến trình | Toast, thanh loading, lịch sử thông báo | Render, Module (nội dung) |
| Resize, ẩn/hiện, kéo thả vùng | Chỉnh sidebar, terminal-zone | Render (thao tác), SQL (kết quả) |

**Có thể làm sau**

| Thành phần | Công dụng | Nhóm |
|---|---|---|
| Trang Settings | Chỉnh cấu hình | Module (mục), SQL (giá trị) |
| Theme | Bộ màu dùng chung | Render, SQL (lựa chọn) |
| Breadcrumbs | Đường dẫn file trên editor | Render |
| Màn hình trống / Welcome | Main-zone khi chưa mở gì | Module |
| Tooltip | Chú thích icon ở activebar | Render (khung), Module (chữ) |
| Layout theo mục đích | Theia gọi là perspective, hiện còn là tính năng thử nghiệm | SQL |

## coding
Mở/tạo project
Topbar [File ▾]  (descriptor do coding đóng góp)
   → command core.coding.project.open | create
   → coding: kiểm buffer dirty
   → DialogPort (main): hộp thoại hệ điều hành
   → core đổi workspace (id + root)
   → scope.changed → coding đổi watcher, renderer nạp lại
Duyệt vị trí: renderer không được biết đường dẫn tuyệt đối. Đề xuất: dùng hộp thoại native ở main: showOpenDialog để mở, showSaveDialog để chọn chỗ và đặt tên khi tạo.
Không hard code: thêm component chung menu; nhãn và command của từng mục là data trong coding/obj/const.
Command và event: bấm nút là gửi command; event (core.coding.project.opened) phát sau khi mở xong. Hiện coding chưa có cả hai.
Đổi workspace: module chưa có cổng để yêu cầu đổi. Cần thêm port vào HostedModuleContext.
Liên kết đang hỏng: workspace.ts gọi coding.watch.switchWorkspace, command này không tồn tại. Watcher cũng chưa được startWatching lúc khởi động. Đề xuất: coding tự nghe scope.changed.
Gốc module và gốc project: cả hai đang dựa vào process.cwd(). Cần tách ra, để thư mục người dùng mở không bị quét và chạy như module.
Ghi nhớ: workspaceId sinh ổn định từ đường dẫn (hash); lưu project gần nhất ở scope app để khôi phục khi mở lại.