# Mục đích và phạm vi

crates/render dựng và hiển thị giao diện IDE bằng GPUI. Module nhận các đóng góp UI từ crate tính năng rồi đặt chúng vào đúng chỗ.
Thuộc render	Không thuộc render
Layout 7 vùng	Logic soạn thảo (coding)
Khung Container và View, tab	Đọc, ghi file mã nguồn
Thu gọn, đổi kích thước, kéo thả	Lưu trạng thái xuống đĩa (main)
Theme và hoạt ảnh cơ bản	Tự vẽ GPU (GPUI đảm nhận)

# Phụ thuộc
Crate	Vai trò	Phụ thuộc vào
ui_api (đề xuất thêm)	Kiểu dữ liệu chung và Registry	gpui
render	Dựng giao diện	ui_api, coding, gpui
coding	Buffer, con trỏ	Không phụ thuộc gpui
main	Khởi động, đăng ký, lưu layout	ui_api, render, coding
Crate tính năng chỉ phụ thuộc ui_api, không phụ thuộc render.

# Cấu trúc thư mục
crates/render/src/
├── lib.rs          # API công khai
├── workspace.rs    # view gốc, ghép 7 vùng
├── request.rs      # xử lý UiRequest (Reveal), badge
├── view_cache.rs   # build một lần, set_active
├── regions/        # title_bar, activity_bar, side_bar, editor_area, panel, status_bar
├── view_frame.rs   # header, thu gọn, actions của View
├── drag.rs         # kéo thả
├── layout.rs       # LayoutState
└── theme.rs        # màu, khoảng cách
# Vùng giao diện
Vùng	Nội dung nhận
TitleBar	Item
ActivityBar	Icon của Container, Item
PrimarySideBar	Container, View
SecondarySideBar	Container, View
EditorArea	Editor Group và tab
Panel	Container, View
StatusBar	Item
# Kiểu đóng góp
Kiểu	Trường chính	Ghi chú
ItemDescriptor	id, slot, order, when, build	Nút, nhãn nhỏ
ViewContainer	id, title, location, order, when	Explorer, Search
ViewDescriptor	id, container, title, order, when, build	Outline, Timeline
Slot gồm region, section (header, toolbar, content, footer) và align (start, center, end).
# API công khai
Chữ ký dự kiến, chưa biên dịch thử.
// ui_api
impl Registry {
    pub fn add(&mut self, c: Contribution) -> Result<(), RegistryError>;
    pub fn validate(&self) -> Result<(), RegistryError>;
    pub fn items(&self, slot: Slot) -> Vec<&ItemDescriptor>;
    pub fn containers(&self, region: Region) -> Vec<&ViewContainer>;
    pub fn views(&self, container_id: &str) -> Vec<&ViewDescriptor>;
}

// Kết quả của ViewDescriptor::build
pub struct BuiltView {
    pub view: AnyView,
    pub set_active: Box<dyn Fn(bool, &mut App)>,
}

// Yêu cầu module gửi cho render
pub enum UiRequest {
    Reveal { view_id: String, by_user: bool },
}

// render
pub fn open_workspace(
    registry: Registry,
    layout: Option<LayoutState>,
    cx: &mut App,
) -> Result<WindowHandle<Workspace>, RenderError>;

impl Workspace {
    pub fn handle_request(&mut self, request: UiRequest, cx: &mut Context<Self>);
}
# Luồng hoạt động
Khởi động
1.  main tạo EventBus và Registry.
2.  Module đăng ký vào Registry.
3.  main đọc layout đã lưu và gọi open_workspace.
4.  render gọi validate, lọc theo when, sắp theo order rồi id, sau đó dựng 7 vùng.
Thao tác trong một module (không qua bus)
ui ──Command──▶ service ──Event──▶ ui ──▶ cx.notify()
Module này cần hiện View của module khác
Module B ──Reveal("b.y")──▶ EventBus (main) ──▶ render
render: kiểm tra View và when
        X.set_active(false)
        build Y nếu chưa có trong cache
        chọn Container của Y
        Y.set_active(true) ──▶ cx.notify()
Với by_user = false (sự kiện nền), render chỉ hiện badge trên Activity Bar và không chuyển View.
# Trạng thái layout
Trường	Ý nghĩa	Lưu xuống đĩa
region_sizes	Kích thước từng vùng	Có
hidden_regions	Vùng đang ẩn	Có
active_containers	Container đang chọn ở mỗi vùng, nhớ cả khi vùng ẩn	Có
collapsed_views	View đang thu gọn	Có
view_locations	Vị trí View do người dùng đổi	Có
view_cache	View đã build, giữ state khi bị ẩn	Không
badges	Container có thông báo chưa xem	Không
render giữ trạng thái trên bộ nhớ. main chịu trách nhiệm lưu và đọc các trường cần lưu.
# Quy tắc
• ID viết snake_case, phân cấp bằng dấu chấm, không chứa vị trí và không đổi sau khi phát hành.
• order cách nhau 10 đơn vị.
• Vùng không có nội dung thì ẩn, riêng EditorArea hiện màn hình trống.
• when chỉ đọc ngữ cảnh, không thay đổi dữ liệu.
• ui.rs được import GPUI, service.rs thì không.
• ui gọi service cùng UC trực tiếp. EventBus chỉ dùng giữa các UC và giữa các module.
• Module chỉ được yêu cầu hiện View, render quyết định. Module không tự ẩn View của module khác.
• Mỗi View chỉ build một lần. View bị ẩn giữ state và tạm dừng việc nền.
# Xử lý lỗi
Tình huống	Xử lý
Trùng ID	DuplicateId, giữ bản đầu
Slot không hợp lệ	InvalidSlot, không đăng ký
Container không tồn tại	UnknownContainer khi validate
Reveal View không tồn tại hoặc when sai	Bỏ qua, ghi cảnh báo
Layout đã lưu bị hỏng	main truyền None, dùng mặc định
Layout trỏ tới View đã gỡ	Bỏ qua và ghi cảnh báo