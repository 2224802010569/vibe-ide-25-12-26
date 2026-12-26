use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::layout::LayoutState;
use crate::registry::Registry;

use super::contract::ButtonSpec;

#[derive(Default)]
pub struct RenderViewState {
    pub button: Option<ButtonSpec>,
    pub lines: Vec<String>,
}

/// Shared handle between the event bus and the Win32 window.
pub struct WindowBridge {
    state: Mutex<RenderViewState>,
    registry: Registry,
    layout: LayoutState,
    hwnd: AtomicIsize,
    on_click: Arc<dyn Fn() + Send + Sync>,
}

impl WindowBridge {
    pub fn new(
        registry: Registry,
        layout: LayoutState,
        on_click: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            state: Mutex::new(RenderViewState::default()),
            registry,
            layout,
            hwnd: AtomicIsize::new(0),
            on_click,
        }
    }

    pub fn update(&self, button: Option<ButtonSpec>, lines: Vec<String>) {
        if let Ok(mut guard) = self.state.lock() {
            guard.button = button;
            guard.lines = lines;
        }
        self.notify_window();
    }

    fn snapshot(&self) -> (Option<ButtonSpec>, Vec<String>) {
        match self.state.lock() {
            Ok(guard) => (guard.button.clone(), guard.lines.clone()),
            Err(_) => (None, Vec::new()),
        }
    }

    fn notify_window(&self) {
        let raw = self.hwnd.load(Ordering::Acquire);
        if raw != 0 {
            #[cfg(windows)]
            unsafe {
                win32::PostMessageW(raw as win32::HWND, win32::WM_APP_SYNC, 0, 0);
            }
        }
    }
}

/// Opens the native window and runs the UI event loop until closed.
#[cfg(windows)]
pub fn run_window(bridge: Arc<WindowBridge>) {
    win32::run(bridge);
}

#[cfg(not(windows))]
pub fn run_window(_bridge: Arc<WindowBridge>) {}

#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use super::WindowBridge;

    pub type HWND = *mut c_void;
    type HINSTANCE = *mut c_void;
    type HMENU = *mut c_void;
    type HICON = *mut c_void;
    type HCURSOR = *mut c_void;
    type HBRUSH = *mut c_void;
    type HGDIOBJ = *mut c_void;
    type LRESULT = isize;
    type WPARAM = usize;
    type LPARAM = isize;
    type UINT = u32;
    type DWORD = u32;
    type ATOM = u16;
    type BOOL = i32;

    const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
    const WS_VISIBLE: DWORD = 0x1000_0000;
    const WS_CHILD: DWORD = 0x4000_0000;
    const WS_VSCROLL: DWORD = 0x0020_0000;
    const WS_BORDER: DWORD = 0x0080_0000;
    const BS_PUSHBUTTON: DWORD = 0x0000_0000;
    const SS_ETCHEDVERT: DWORD = 0x0000_0011;
    const ES_MULTILINE: DWORD = 0x0004;
    const ES_AUTOVSCROLL: DWORD = 0x0040;
    const ES_READONLY: DWORD = 0x0800;
    const CW_USEDEFAULT: i32 = -0x8000_0000;
    const COLOR_WINDOW: usize = 5;
    const DEFAULT_GUI_FONT: i32 = 17;
    const GWLP_USERDATA: i32 = -21;
    const SW_SHOW: i32 = 5;
    const SW_HIDE: i32 = 0;

    const WM_CREATE: UINT = 0x0001;
    const WM_DESTROY: UINT = 0x0002;
    const WM_SIZE: UINT = 0x0005;
    const WM_SETFONT: UINT = 0x0030;
    const WM_COMMAND: UINT = 0x0111;
    pub const WM_APP_SYNC: UINT = 0x8001;
    const BN_CLICKED: u16 = 0;

    const SIDEBAR_HEADER_ID: usize = 1001;
    const BTN_CTRL_ID: usize = 1002;
    const DIVIDER_ID: usize = 1003;
    const EDITOR_HEADER_ID: usize = 1004;
    const EDITOR_CTRL_ID: usize = 1005;

    const DIVIDER_WIDTH: i32 = 2;
    const HEADER_HEIGHT: i32 = 20;
    const PADDING: i32 = 12;
    const GAP: i32 = 8;
    const BTN_HEIGHT: i32 = 34;

    #[repr(C)]
    struct WNDCLASSEXW {
        cb_size: UINT,
        style: UINT,
        lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: HINSTANCE,
        h_icon: HICON,
        h_cursor: HCURSOR,
        hbr_background: HBRUSH,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: HICON,
    }

    #[repr(C)]
    struct CREATESTRUCTW {
        lp_create_params: *mut c_void,
        h_instance: HINSTANCE,
        h_menu: HMENU,
        hwnd_parent: HWND,
        cy: i32,
        cx: i32,
        y: i32,
        x: i32,
        style: i32,
        lpsz_name: *const u16,
        lpsz_class: *const u16,
        dw_ex_style: DWORD,
    }

    #[repr(C)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct MSG {
        hwnd: HWND,
        message: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
        time: DWORD,
        pt: POINT,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn GetStockObject(i: i32) -> HGDIOBJ;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
        fn CreateWindowExW(
            dw_ex_style: DWORD,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: DWORD,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: HWND,
            h_menu: HMENU,
            h_instance: HINSTANCE,
            lp_param: *mut c_void,
        ) -> HWND;
        fn DefWindowProcW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        fn GetMessageW(
            lp_msg: *mut MSG,
            hwnd: HWND,
            w_msg_filter_min: UINT,
            w_msg_filter_max: UINT,
        ) -> BOOL;
        fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
        fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
        fn PostQuitMessage(n_exit_code: i32);
        pub fn PostMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
        fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        fn SetWindowTextW(hwnd: HWND, lp_string: *const u16) -> BOOL;
        fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
        fn GetDlgItem(h_dlg: HWND, n_id_dlg_item: i32) -> HWND;
        fn SetWindowLongPtrW(hwnd: HWND, n_index: i32, dw_new_long: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: HWND, n_index: i32) -> isize;
        fn MoveWindow(
            hwnd: HWND,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            b_repaint: BOOL,
        ) -> BOOL;
        fn GetClientRect(hwnd: HWND, lp_rect: *mut RECT) -> BOOL;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct WindowContext {
        bridge: Arc<WindowBridge>,
    }

    pub fn run(bridge: Arc<WindowBridge>) {
        let class_name = to_wide("VibeIdeWindowClass");
        let title = to_wide("vibe-ide");

        unsafe {
            let h_instance = GetModuleHandleW(ptr::null());
            let wc = WNDCLASSEXW {
                cb_size: size_of::<WNDCLASSEXW>() as UINT,
                style: 0,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance,
                h_icon: ptr::null_mut(),
                h_cursor: ptr::null_mut(),
                hbr_background: (COLOR_WINDOW + 1) as HBRUSH,
                lpsz_menu_name: ptr::null(),
                lpsz_class_name: class_name.as_ptr(),
                h_icon_sm: ptr::null_mut(),
            };
            RegisterClassExW(&wc);

            let ctx = Box::new(WindowContext {
                bridge: bridge.clone(),
            });
            let ctx_ptr = Box::into_raw(ctx) as *mut c_void;

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                900,
                600,
                ptr::null_mut(),
                ptr::null_mut(),
                h_instance,
                ctx_ptr,
            );

            if hwnd.is_null() {
                drop(Box::from_raw(ctx_ptr as *mut WindowContext));
                return;
            }

            bridge.hwnd.store(hwnd as isize, Ordering::Release);
            let mut rect = std::mem::zeroed::<RECT>();
            if GetClientRect(hwnd, &mut rect) != 0 {
                layout_controls(hwnd, rect.right - rect.left, rect.bottom - rect.top, &bridge);
            }
            sync_controls(hwnd, &bridge);

            let mut msg = std::mem::zeroed::<MSG>();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            bridge.hwnd.store(0, Ordering::Release);
            let stored = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            if stored != 0 {
                drop(Box::from_raw(stored as *mut WindowContext));
            }
        }
    }

    unsafe fn create_child_control(
        parent: HWND,
        h_instance: HINSTANCE,
        class_name: &str,
        text: &str,
        style: DWORD,
        ctrl_id: usize,
        font: HGDIOBJ,
    ) {
        let class_wide = to_wide(class_name);
        let text_wide = to_wide(text);
        let ctrl = unsafe {
            CreateWindowExW(
                0,
                class_wide.as_ptr(),
                text_wide.as_ptr(),
                WS_CHILD | style,
                0,
                0,
                0,
                0,
                parent,
                ctrl_id as HMENU,
                h_instance,
                ptr::null_mut(),
            )
        };
        if !ctrl.is_null() {
            unsafe { SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1) };
        }
    }

    unsafe fn create_controls(hwnd: HWND, h_instance: HINSTANCE) {
        let font = unsafe { GetStockObject(DEFAULT_GUI_FONT) };
        unsafe {
            create_child_control(
                hwnd,
                h_instance,
                "STATIC",
                "PrimarySideBar",
                WS_VISIBLE,
                SIDEBAR_HEADER_ID,
                font,
            );
            create_child_control(
                hwnd,
                h_instance,
                "BUTTON",
                "",
                BS_PUSHBUTTON,
                BTN_CTRL_ID,
                font,
            );
            create_child_control(
                hwnd,
                h_instance,
                "STATIC",
                "",
                WS_VISIBLE | SS_ETCHEDVERT,
                DIVIDER_ID,
                font,
            );
            create_child_control(
                hwnd,
                h_instance,
                "STATIC",
                "EditorArea",
                WS_VISIBLE,
                EDITOR_HEADER_ID,
                font,
            );
            create_child_control(
                hwnd,
                h_instance,
                "EDIT",
                "",
                WS_VISIBLE | WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                EDITOR_CTRL_ID,
                font,
            );
        }
    }

    unsafe fn move_ctrl(hwnd: HWND, ctrl_id: usize, x: i32, y: i32, w: i32, h: i32) {
        let child = unsafe { GetDlgItem(hwnd, ctrl_id as i32) };
        if !child.is_null() {
            unsafe { MoveWindow(child, x, y, w.max(0), h.max(0), 1) };
        }
    }

    unsafe fn set_ctrl_visible(hwnd: HWND, ctrl_id: usize, visible: bool) {
        let child = unsafe { GetDlgItem(hwnd, ctrl_id as i32) };
        if !child.is_null() {
            let cmd = if visible { SW_SHOW } else { SW_HIDE };
            unsafe { ShowWindow(child, cmd) };
        }
    }

    unsafe fn layout_controls(hwnd: HWND, width: i32, height: i32, bridge: &WindowBridge) {
        let rects = crate::layout::compute_rects(width, height, &bridge.registry, &bridge.layout);
        let sidebar = rects.primary_sidebar;
        let show_sidebar = sidebar.is_visible();

        unsafe {
            set_ctrl_visible(hwnd, SIDEBAR_HEADER_ID, show_sidebar);
            set_ctrl_visible(hwnd, DIVIDER_ID, show_sidebar);
        }

        if show_sidebar {
            let sb_w = (sidebar.w - 2 * PADDING).max(0);
            let sb_btn_y = sidebar.y + PADDING + HEADER_HEIGHT + GAP;
            unsafe {
                move_ctrl(hwnd, SIDEBAR_HEADER_ID, sidebar.x + PADDING, sidebar.y + PADDING, sb_w, HEADER_HEIGHT);
                move_ctrl(hwnd, BTN_CTRL_ID, sidebar.x + PADDING, sb_btn_y, sb_w, BTN_HEIGHT);
                move_ctrl(hwnd, DIVIDER_ID, sidebar.x + sidebar.w - DIVIDER_WIDTH, sidebar.y, DIVIDER_WIDTH, sidebar.h);
            }
        }

        let ed = rects.editor_area;
        let ed_w = (ed.w - 2 * PADDING).max(0);
        let ed_content_y = ed.y + PADDING + HEADER_HEIGHT + GAP;
        let ed_h = (ed.h - PADDING - HEADER_HEIGHT - GAP - PADDING).max(0);
        unsafe {
            move_ctrl(hwnd, EDITOR_HEADER_ID, ed.x + PADDING, ed.y + PADDING, ed_w, HEADER_HEIGHT);
            move_ctrl(hwnd, EDITOR_CTRL_ID, ed.x + PADDING, ed_content_y, ed_w, ed_h);
        }
    }

    unsafe fn sync_controls(hwnd: HWND, bridge: &WindowBridge) {
        let (button, lines) = bridge.snapshot();
        let btn_hwnd = unsafe { GetDlgItem(hwnd, BTN_CTRL_ID as i32) };
        if !btn_hwnd.is_null() {
            match button {
                Some(spec) => {
                    let wide = to_wide(&spec.label);
                    unsafe {
                        SetWindowTextW(btn_hwnd, wide.as_ptr());
                        ShowWindow(btn_hwnd, SW_SHOW);
                    }
                }
                None => unsafe {
                    ShowWindow(btn_hwnd, SW_HIDE);
                },
            }
        }

        let editor_hwnd = unsafe { GetDlgItem(hwnd, EDITOR_CTRL_ID as i32) };
        if !editor_hwnd.is_null() {
            let text = lines.join("\r\n");
            let wide = to_wide(&text);
            unsafe { SetWindowTextW(editor_hwnd, wide.as_ptr()) };
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_CREATE => {
                let cs = unsafe { &*(l_param as *const CREATESTRUCTW) };
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lp_create_params as isize);
                    create_controls(hwnd, cs.h_instance);
                }
                0
            }
            WM_SIZE => {
                let width = (l_param & 0xFFFF) as i16 as i32;
                let height = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
                if ptr != 0 {
                    let ctx = unsafe { &*(ptr as *const WindowContext) };
                    unsafe { layout_controls(hwnd, width, height, &ctx.bridge) };
                }
                0
            }
            WM_APP_SYNC => {
                let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
                if ptr != 0 {
                    let ctx = unsafe { &*(ptr as *const WindowContext) };
                    unsafe { sync_controls(hwnd, &ctx.bridge) };
                }
                0
            }
            WM_COMMAND => {
                let ctrl_id = w_param & 0xFFFF;
                let notify_code = ((w_param >> 16) & 0xFFFF) as u16;
                if ctrl_id == BTN_CTRL_ID && notify_code == BN_CLICKED {
                    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
                    if ptr != 0 {
                        let ctx = unsafe { &*(ptr as *const WindowContext) };
                        (ctx.bridge.on_click)();
                    }
                }
                0
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }
}
