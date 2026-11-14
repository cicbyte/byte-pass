//! win32 —— GPUI 没包住的原生窗口能力（Windows）：全局快捷键、托盘图标、置顶 / 鼠标穿透 / 显隐，
//! 以及单实例。快速搜索 / 快速添加等独立窗口靠这些对齐 Tauri 版的行为。
//!
//! 快捷键消息和托盘回调需要一个属于自己的消息循环，所以起一条线程跑一个隐藏窗口；
//! 线程里收到的事件经 channel 送回界面线程（界面线程一侧在 `floating` 里 await）。
//! 其它平台给空实现（项目目前只在 Windows 上跑）。

/// 窗口句柄（用 isize，免得 windows crate 的类型漏到外面）
pub type Hwnd = isize;

/// 原生线程报上来的事件
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeEvent {
    /// 快捷键按下（注册时给的 id）
    Hotkey(u32),
    /// 托盘图标被左键点了一下
    TrayClick,
    /// 托盘右键菜单选了一项（0 = 没选，点别处关掉了）
    TrayMenu(u32),
    /// 某个窗口被移动 / 改了大小（本进程的顶层窗口；拖动、系统缩放、外部 SetWindowPos 都算）
    Moved(Hwnd),
}

// 托盘菜单的命令 id
pub const TRAY_TOGGLE: u32 = 1;
pub const TRAY_LOCK: u32 = 2;
pub const TRAY_QUIT: u32 = 3;

/// 窗口矩形（物理像素，屏幕坐标）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

// ===== Windows =====
#[cfg(windows)]
mod imp {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;
    use std::time::Duration;

    use gpui_kit::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject, GdiFlush,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};
    use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
    };
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, EVENT_OBJECT_LOCATIONCHANGE, FindWindowW, GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowRect,
        GWL_EXSTYLE, GWL_STYLE, HICON, ICONINFO, IDI_APPLICATION, IsIconic, IsWindowVisible, IsZoomed, LoadIconW, MF_SEPARATOR, MF_STRING, MSG,
        PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, ShowWindowAsync, SWP_FRAMECHANGED, SW_HIDE, SW_MAXIMIZE, SW_RESTORE, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_NOZORDER,
        TranslateMessage, TrackPopupMenuEx, WINEVENT_OUTOFCONTEXT, WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_HOTKEY, WM_LBUTTONDBLCLK,
        WM_LBUTTONDOWN, WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_CLIPCHILDREN, WS_VISIBLE, WS_CLIPSIBLINGS, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
        WS_EX_TRANSPARENT, WS_OVERLAPPED, WS_POPUP,
    };

    use super::{Hwnd, NativeEvent, WinRect, TRAY_LOCK, TRAY_QUIT, TRAY_TOGGLE};

    const WM_APP_CMD: u32 = WM_APP + 1;
    const WM_APP_EXIT: u32 = WM_APP + 2;
    const WM_APP_TRAY: u32 = WM_APP + 3;
    /// 自测专用：等同托盘菜单「退出」（真菜单是模态的，脚本点不了）
    const WM_APP_TEST_QUIT: u32 = WM_APP + 4;
    const TRAY_ID: u32 = 1;
    const CLASS: PCWSTR = w!("byte-pass-native");
    // TrackPopupMenuEx 的标志位（SDK 里是 TRACK_POPUP_MENU_FLAGS 类型，这里直接给数值）
    const TPM_RIGHTBUTTON: u32 = 0x2;
    const TPM_NONOTIFY: u32 = 0x80;
    const TPM_RETURNCMD: u32 = 0x100;

    /// 托盘图标：32 位、第一行在顶上的 BGRA 位图
    #[derive(Clone)]
    struct IconSpec {
        w: i32,
        h: i32,
        bgra: Vec<u8>,
    }

    /// 界面线程 → 原生线程的命令
    enum Cmd {
        /// 放 / 换托盘图标；None = 摘掉
        Tray(Option<IconSpec>),
        /// 注册（Some）/ 注销（None）全局快捷键。窗口是原生线程的，RegisterHotKey 也只能在它上面调
        /// （别的线程调会报「无效窗口；它属于另一线程」），所以排进队列、结果经 reply 送回界面线程
        Hotkey { id: u32, accel: Option<String>, reply: Sender<Result<(), String>> },
        Exit,
    }

    /// 原生消息线程 + 它那个隐藏窗口
    pub struct Native {
        hwnd: Hwnd,
        cmds: Arc<Mutex<VecDeque<Cmd>>>,
        thread: Option<JoinHandle<()>>,
    }

    thread_local! {
        static SINK: RefCell<Option<Box<dyn FnMut(NativeEvent)>>> = const { RefCell::new(None) };
        static QUEUE: RefCell<Option<Arc<Mutex<VecDeque<Cmd>>>>> = const { RefCell::new(None) };
        /// 当前的托盘图标（资源管理器重启后要重放）
        static ICON: RefCell<Option<IconSpec>> = const { RefCell::new(None) };
    }

    impl Native {
        /// 起原生消息线程；线程起不来（极少见）返回 None，调用方当作「这些能力不可用」
        pub fn start(on_event: impl FnMut(NativeEvent) + Send + 'static) -> Option<Native> {
            let (ready_tx, ready_rx) = channel::<Option<Hwnd>>();
            let cmds = Arc::new(Mutex::new(VecDeque::new()));
            let thread = std::thread::Builder::new()
                .name("byte-pass-native".into())
                .spawn({
                    let cmds = cmds.clone();
                    move || run(cmds, on_event, ready_tx)
                })
                .ok()?;
            let hwnd = ready_rx.recv_timeout(Duration::from_secs(5)).ok().flatten()?;
            Some(Native { hwnd, cmds, thread: Some(thread) })
        }

        /// 放 / 换托盘图标（None = 先不放）；参数是 8 位 RGBA
        pub fn set_tray(&self, icon: Option<(u32, u32, Vec<u8>)>) {
            self.send(Cmd::Tray(icon.map(|(w, h, rgba)| icon_spec(w, h, &rgba))));
        }

        /// 摘掉托盘图标
        pub fn remove_tray(&self) {
            self.send(Cmd::Tray(None));
        }

        /// 注册全局快捷键；已被别的程序占用时返回 Err。同一个 id 再注册就是替换。
        /// 在原生线程上执行，这里等回执（它那边不碰界面线程，不会互等）
        pub fn register_hotkey(&self, id: u32, accel: &str) -> Result<(), String> {
            let (tx, rx) = channel();
            if !self.send(Cmd::Hotkey { id, accel: Some(accel.to_string()), reply: tx }) {
                return Err("原生消息线程已退出".into());
            }
            rx.recv_timeout(Duration::from_secs(2)).map_err(|_| "注册快捷键超时".to_string())?
        }

        /// 注销快捷键
        pub fn unregister_hotkey(&self, id: u32) {
            let (tx, _rx) = channel();
            let _ = self.send(Cmd::Hotkey { id, accel: None, reply: tx });
        }

        fn send(&self, cmd: Cmd) -> bool {
            if let Ok(mut q) = self.cmds.lock() {
                q.push_back(cmd);
            }
            unsafe { PostMessageW(Some(hwnd(self.hwnd)), WM_APP_CMD, WPARAM(0), LPARAM(0)).is_ok() }
        }
    }

    impl Drop for Native {
        fn drop(&mut self) {
            // 窗口已经没了（消息投不出去）就别等了
            if self.send(Cmd::Exit) {
                if let Some(t) = self.thread.take() {
                    let _ = t.join();
                }
            }
        }
    }

    /// 原生线程主体：建隐藏窗口 → 跑消息循环
    fn run(cmds: Arc<Mutex<VecDeque<Cmd>>>, on_event: impl FnMut(NativeEvent) + 'static, ready: Sender<Option<Hwnd>>) {
        SINK.with(|s| *s.borrow_mut() = Some(Box::new(on_event)));
        QUEUE.with(|q| *q.borrow_mut() = Some(cmds));
        let window = create_window();
        let _ = ready.send(window.map(|h| h.0 as isize));
        let Some(hwnd) = window else { return };
        let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        // 本进程窗口一移动 / 改大小就收到回调（悬浮窗据此做拖动反馈 + 防抖落盘几何）
        let hook = unsafe {
            SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(win_event_proc), GetCurrentProcessId(), 0, WINEVENT_OUTOFCONTEXT)
        };
        let mut msg = MSG::default();
        loop {
            // GetMessageW：0 = 该退出了，-1 = 出错
            if unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 <= 0 {
                break;
            }
            // 资源管理器重启过：托盘图标得重放
            if msg.message == taskbar_created {
                let icon = ICON.with(|i| i.borrow().clone());
                if icon.is_some() {
                    unsafe { tray_add(hwnd, icon.as_ref()) };
                }
                continue;
            }
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        // 收尾：摘钩子；图标还在（没走正常的退出路径）就摘掉，不留幽灵
        unsafe { let _ = UnhookWinEvent(hook); }
        if ICON.with(|i| i.borrow_mut().take()).is_some() {
            unsafe { tray_add(hwnd, None) };
        }
        SINK.with(|s| *s.borrow_mut() = None);
        QUEUE.with(|q| *q.borrow_mut() = None);
    }

    fn create_window() -> Option<HWND> {
        unsafe {
            let hinstance = GetModuleHandleW(None).ok()?.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance,
                lpszClassName: CLASS,
                ..Default::default()
            };
            // 类可能已经注册过（同名），RegisterClassW 的失败不用管
            let _ = RegisterClassW(&class);
            // 不显示、不进任务栏的普通顶层窗口（托盘菜单要用 SetForegroundWindow，消息窗口不行）
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS,
                w!("byte-pass-native"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinstance),
                None,
            )
            .ok()
        }
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_APP_CMD => {
                drain(hwnd);
                LRESULT(0)
            }
            WM_APP_TRAY => {
                // lParam 低位 = 鼠标消息
                match (lparam.0 & 0xffff) as u32 {
                    WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => emit(NativeEvent::TrayClick),
                    WM_RBUTTONUP => tray_menu(hwnd),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_APP_TEST_QUIT if scene_has("tray") => {
                emit(NativeEvent::TrayMenu(TRAY_QUIT));
                LRESULT(0)
            }
            // 新系统托盘右键直接发这条（不走回调消息）
            WM_CONTEXTMENU => {
                tray_menu(hwnd);
                LRESULT(0)
            }
            WM_HOTKEY => {
                emit(NativeEvent::Hotkey(wparam.0 as u32));
                LRESULT(0)
            }
            WM_APP_EXIT => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// 窗口位置钩子：只认顶层窗口自己的位置变化（OBJID_WINDOW / 子对象 0）
    unsafe extern "system" fn win_event_proc(
        _hook: HWINEVENTHOOK,
        _event: u32,
        hwnd: HWND,
        id_object: i32,
        id_child: i32,
        _thread: u32,
        _time: u32,
    ) {
        if id_object == 0 && id_child == 0 && !hwnd.is_invalid() {
            emit(NativeEvent::Moved(hwnd.0 as isize));
        }
    }

    /// 取走界面线程塞进来的命令
    fn drain(hwnd: HWND) {
        let cmds = QUEUE.with(|q| q.borrow().clone());
        let Some(cmds) = cmds else { return };
        loop {
            let cmd = cmds.lock().ok().and_then(|mut q| q.pop_front());
            match cmd {
                Some(Cmd::Tray(icon)) => {
                    ICON.with(|i| *i.borrow_mut() = icon);
                    let spec = ICON.with(|i| i.borrow().clone());
                    unsafe { tray_add(hwnd, spec.as_ref()) };
                }
                Some(Cmd::Hotkey { id, accel, reply }) => {
                    let res = match accel {
                        Some(accel) => register_hotkey_here(hwnd, id, &accel),
                        None => {
                            unsafe { let _ = UnregisterHotKey(Some(hwnd), id as i32); }
                            Ok(())
                        }
                    };
                    let _ = reply.send(res);
                }
                Some(Cmd::Exit) => unsafe {
                    let _ = DestroyWindow(hwnd);
                },
                None => break,
            }
        }
    }

    fn emit(ev: NativeEvent) {
        SINK.with(|s| {
            if let Some(f) = s.borrow_mut().as_mut() {
                f(ev);
            }
        });
    }

    /// 自测场景名里带不带某段（见 floating::init）
    fn scene_has(part: &str) -> bool {
        std::env::var_os("BP_SCENE").is_some_and(|s| s.to_string_lossy().contains(part))
    }

    /// 托盘图标增删的结果：失败总是记一笔；自测（场景名带 tray）成功也记，脚本靠它确认
    fn log_tray(what: &str, ok: bool) {
        if !ok || scene_has("tray") {
            eprintln!("[tray] {what} ok={ok}");
        }
    }

    unsafe fn tray_add(hwnd: HWND, icon: Option<&IconSpec>) {
        let Some(icon) = icon else {
            let nid = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: TRAY_ID, ..Default::default() };
            log_tray("NIM_DELETE", Shell_NotifyIconW(NIM_DELETE, &nid).as_bool());
            return;
        };
        let mut tip = [0u16; 128];
        for (i, c) in "byte-pass".encode_utf16().enumerate() {
            tip[i] = c;
        }
        let nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_APP_TRAY,
            hIcon: icon_from_bgra(icon).or_else(|| LoadIconW(None, IDI_APPLICATION).ok()).unwrap_or_default(),
            szTip: tip,
            ..Default::default()
        };
        // 同一个 (hWnd, uID) 只能有一份：先改，改不动再加
        let ok = Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() || Shell_NotifyIconW(NIM_ADD, &nid).as_bool();
        log_tray("NIM_ADD", ok);
    }

    /// RGBA 位图 → 图标。颜色位图自带 alpha，掩码给一张全零的单色图就行
    unsafe fn icon_from_bgra(spec: &IconSpec) -> Option<HICON> {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: spec.w,
                // 负数 = 第一行在顶上，和图片行的顺序一致
                biHeight: -spec.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(color.into());
            return None;
        }
        std::ptr::copy_nonoverlapping(spec.bgra.as_ptr(), bits as *mut u8, spec.bgra.len());
        let _ = GdiFlush();
        let mask = CreateBitmap(spec.w, spec.h, 1, 1, None);
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }

    fn icon_spec(w: u32, h: u32, rgba: &[u8]) -> IconSpec {
        let mut bgra = Vec::with_capacity(rgba.len());
        for px in rgba.chunks_exact(4) {
            bgra.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
        IconSpec { w: w as i32, h: h as i32, bgra }
    }

    /// 托盘右键菜单：显示/隐藏 · 悬浮卡片 · 全屏弹幕 · 退出（同步等用户选完）
    unsafe fn tray_menu(hwnd: HWND) {
        let Ok(menu) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(menu, MF_STRING, TRAY_TOGGLE as usize, w!("显示主窗口"));
        let _ = AppendMenuW(menu, MF_STRING, TRAY_LOCK as usize, w!("锁定保险库"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, TRAY_QUIT as usize, w!("退出"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        // 菜单要能点外面关掉：先把这个线程的窗口提到前台，选完再补一条空消息
        let _ = SetForegroundWindow(hwnd);
        let picked = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, hwnd, None).0 as u32;
        let _ = DestroyMenu(menu);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        emit(NativeEvent::TrayMenu(picked));
    }

    // ===== 窗口 =====

    fn hwnd(raw: Hwnd) -> HWND {
        HWND(raw as *mut core::ffi::c_void)
    }

    /// GPUI 窗口 → 句柄（0 = 拿不到）
    pub fn hwnd_of(window: &Window) -> Hwnd {
        HasWindowHandle::window_handle(window).ok().and_then(|h| match h.as_raw() {
            RawWindowHandle::Win32(w) => Some(w.hwnd.get() as Hwnd),
            _ => None,
        }).unwrap_or(0)
    }

    /// 只改本窗口与输入法上下文的关联（不改系统输入法，其它应用不受影响）：
    /// 密码框聚焦时关闭 IME 避免中文候选干扰；失焦时恢复默认。
    pub fn set_ime_enabled(raw: Hwnd, enabled: bool) {
        use windows::Win32::UI::Input::Ime::{
            CPS_COMPLETE, HIMC, IACE_DEFAULT, ImmAssociateContextEx, ImmGetContext, ImmNotifyIME,
            ImmReleaseContext, NI_COMPOSITIONSTR,
        };
        use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
        if raw == 0 {
            return;
        }
        unsafe {
            let h = hwnd(raw);
            if enabled {
                let _ = ImmAssociateContextEx(h, HIMC::default(), IACE_DEFAULT);
            } else {
                // 结束未提交的拼音组合，避免切到密码框时丢字
                if GetFocus() == h {
                    let ctx = ImmGetContext(h);
                    if !ctx.is_invalid() {
                        let _ = ImmNotifyIME(ctx, NI_COMPOSITIONSTR, CPS_COMPLETE, 0);
                        let _ = ImmReleaseContext(h, ctx);
                    }
                }
                let _ = ImmAssociateContextEx(h, HIMC::default(), 0);
            }
        }
    }

    pub fn set_topmost(raw: Hwnd, on: bool) {
        // HWND_TOPMOST = -1，HWND_NOTOPMOST = -2
        let after = HWND(if on { -1isize } else { -2isize } as *mut core::ffi::c_void);
        unsafe { let _ = SetWindowPos(hwnd(raw), Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
    }

    /// 鼠标穿透：整个窗口不接鼠标，点击落到下面的窗口上。
    /// 必须连同 WS_EX_LAYERED 一起设：只设 WS_EX_TRANSPARENT 只是绘制顺序上的透明，命中测试照样命中
    pub fn set_click_through(raw: Hwnd, on: bool) {
        unsafe {
            let h = hwnd(raw);
            let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
            let mut ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            ex = if on { ex | bits } else { ex & !bits };
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex);
            let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        }
    }

    /// 改成真正的无边框弹出窗，并摆到 `r`（物理像素）。
    ///
    /// GPUI 把 PopUp 窗口建成样式 0，系统会按「重叠窗口」给它补上 WS_CAPTION：窗口外圈多出一圈看不见的
    /// 边框，客户区比窗口小一圈还整体上移几像素——配置里的位置对不上，每开一次还会往上漂。
    /// 改成 WS_POPUP 后外框 = 客户区。
    pub fn make_frameless(raw: Hwnd, r: WinRect) {
        unsafe {
            let h = hwnd(raw);
            let keep = (GetWindowLongPtrW(h, GWL_STYLE) as u32) & (WS_CLIPSIBLINGS.0 | WS_CLIPCHILDREN.0);
            SetWindowLongPtrW(h, GWL_STYLE, (WS_POPUP.0 | WS_VISIBLE.0 | keep) as isize);
            let _ = SetWindowPos(h, None, r.x, r.y, r.w.max(1), r.h.max(1), SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        }
    }

    /// 显示；`activate` = 顺便激活（抢焦点）
    pub fn show(raw: Hwnd, activate: bool) {
        unsafe {
            let h = hwnd(raw);
            // 藏起来之前是最小化的：先还原（托盘「显示/隐藏」唤回）
            let _ = ShowWindow(h, if IsIconic(h).as_bool() { SW_RESTORE } else { SW_SHOWNA });
            if activate {
                let _ = SetForegroundWindow(h);
            }
        }
    }

    pub fn hide(raw: Hwnd) {
        unsafe { let _ = ShowWindow(hwnd(raw), SW_HIDE); }
    }

    /// Maximize <-> restore, whichever the window is not in right now.
    ///
    /// GPUI's `zoom_window` on Windows only ever maximizes (the platform has no restore), so the
    /// self-drawn button switches on `IsZoomed` itself. Async on purpose: a synchronous ShowWindow
    /// would deliver WM_SIZE inside the mouse-down listener, while the window is already borrowed,
    /// and GPUI would silently drop its own resize notification.
    pub fn toggle_maximize(raw: Hwnd) {
        unsafe {
            let h = hwnd(raw);
            let _ = ShowWindowAsync(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE });
        }
    }

    pub fn is_visible(raw: Hwnd) -> bool {
        unsafe { IsWindowVisible(hwnd(raw)).as_bool() }
    }

    pub fn rect(raw: Hwnd) -> Option<WinRect> {
        unsafe {
            let mut r = RECT::default();
            GetWindowRect(hwnd(raw), &mut r).ok()?;
            Some(WinRect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top })
        }
    }

    pub fn set_rect(raw: Hwnd, r: WinRect) {
        unsafe { let _ = SetWindowPos(hwnd(raw), None, r.x, r.y, r.w.max(1), r.h.max(1), SWP_NOZORDER | SWP_NOACTIVATE); }
    }

    // ===== 全局快捷键 =====

    /// 解析并注册（只能在这个线程上调，窗口是它的）；已被别的程序占用时返回 Err
    fn register_hotkey_here(hwnd: HWND, id: u32, accel: &str) -> Result<(), String> {
        let (mods, vk) = parse_accel(accel)?;
        unsafe { RegisterHotKey(Some(hwnd), id as i32, mods, vk).map_err(|e| format!("快捷键 {accel} 注册失败：{e}")) }
    }



    /// "Alt+Shift+F" → (修饰键, 虚拟键码)。修饰键：Alt / Option、Shift、Ctrl / Control、Meta / Super / Cmd / Command / Win
    fn parse_accel(accel: &str) -> Result<(HOT_KEY_MODIFIERS, u32), String> {
        let mut mods = HOT_KEY_MODIFIERS(MOD_NOREPEAT.0);
        let mut key: Option<String> = None;
        for part in accel.split('+').map(str::trim).filter(|s| !s.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "alt" | "option" => mods |= MOD_ALT,
                "shift" => mods |= MOD_SHIFT,
                "ctrl" | "control" => mods |= MOD_CONTROL,
                "meta" | "super" | "cmd" | "command" | "win" => mods |= MOD_WIN,
                _ => {
                    if key.is_some() {
                        return Err(format!("快捷键「{accel}」里只能有一个按键"));
                    }
                    key = Some(part.to_ascii_lowercase());
                }
            }
        }
        let vk = vk_of(key.as_deref().ok_or_else(|| format!("快捷键「{accel}」缺少按键"))?)?;
        Ok((mods, vk))
    }

    /// 按键名 → 虚拟键码
    fn vk_of(key: &str) -> Result<u32, String> {
        let upper = key.to_ascii_uppercase();
        if let [b] = upper.as_bytes() {
            if b.is_ascii_alphanumeric() {
                return Ok(*b as u32);
            }
        }
        Ok(match upper.as_str() {
            k if k.starts_with('F') && k[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n)) => 0x6F + k[1..].parse::<u32>().unwrap(),
            "UP" => 0x26,
            "DOWN" => 0x28,
            "LEFT" => 0x25,
            "RIGHT" => 0x27,
            "SPACE" => 0x20,
            "TAB" => 0x09,
            "ENTER" | "RETURN" => 0x0D,
            "ESCAPE" | "ESC" => 0x1B,
            "HOME" => 0x24,
            "END" => 0x23,
            "PAGEUP" | "PRIOR" => 0x21,
            "PAGEDOWN" | "NEXT" => 0x22,
            "INSERT" => 0x2D,
            "DELETE" | "DEL" => 0x2E,
            "BACKSPACE" => 0x08,
            "," => 0xBC,
            "." => 0xBE,
            "/" => 0xBF,
            ";" => 0xBA,
            "'" => 0xDE,
            "[" => 0xDB,
            "]" => 0xDD,
            "\\" => 0xDC,
            "-" => 0xBD,
            "=" => 0xBB,
            "`" => 0xC0,
            _ => return Err(format!("不认识的按键「{key}」")),
        })
    }

    // ===== 单实例 =====

    fn windows_credential_pids() -> Vec<u32> {
        use windows::core::BOOL;
        use windows::Win32::Foundation::LPARAM;
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
        };
        static PIDS: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
        unsafe extern "system" fn enum_proc(
            hwnd: windows::Win32::Foundation::HWND,
            _l: LPARAM,
        ) -> BOOL {
            unsafe {
                if IsWindowVisible(hwnd).as_bool() && is_credential_window(hwnd) {
                    let mut pid = 0u32;
                    GetWindowThreadProcessId(hwnd, Some(&mut pid));
                    if let Ok(mut v) = PIDS.lock() {
                        if !v.contains(&pid) {
                            v.push(pid);
                        }
                    }
                }
            }
            BOOL(1)
        }
        if let Ok(mut v) = PIDS.lock() {
            v.clear();
        }
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(0));
        }
        PIDS.lock().map(|v| v.clone()).unwrap_or_default()
    }

    /// 是否为凭据 / Hello 验证窗口
    fn is_credential_window(hwnd: windows::Win32::Foundation::HWND) -> bool {
        use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowTextW};
        unsafe {
            let mut cls = [0u16; 64];
            let n = GetClassNameW(hwnd, &mut cls);
            let cls = String::from_utf16_lossy(&cls[..n as usize]);
            let mut title = [0u16; 128];
            let m = GetWindowTextW(hwnd, &mut title);
            let title = String::from_utf16_lossy(&title[..m as usize]);
            cls.contains("Credential")
                || cls.contains("CredUI")
                || title.contains("安全")
                || title.contains("Security")
                || title.contains("Hello")
        }
    }

    /// 当前可见的凭据/Hello 验证窗口所属进程（用于区分新旧弹窗）
    pub fn credential_dialog_pids() -> Vec<u32> {
        windows_credential_pids()
    }

    /// 只把「不在 known 里的新弹窗」提到最前——历史残留弹窗不动，避免一次顶出好几层
    pub fn raise_new_credential_dialog(known: &[u32]) {
        use windows::core::BOOL;
        use windows::Win32::Foundation::LPARAM;
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow,
            SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
        };
        static KNOWN: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
        if let Ok(mut v) = KNOWN.lock() {
            *v = known.to_vec();
        }
        unsafe extern "system" fn enum_proc(
            hwnd: windows::Win32::Foundation::HWND,
            _l: LPARAM,
        ) -> BOOL {
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() || !is_credential_window(hwnd) {
                    return BOOL(1);
                }
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                let is_known = KNOWN.lock().map(|v| v.contains(&pid)).unwrap_or(false);
                if is_known {
                    return BOOL(1);
                }
                let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
                let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                let _ = SetForegroundWindow(hwnd);
            }
            BOOL(1)
        }
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(0));
        }
    }

    /// 系统是否为深色模式（读 HKCU ...\Personalize\AppsUseLightTheme，0 = 深色）
    pub fn system_is_dark() -> bool {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
        };
        let mut val = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut val as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        ok.is_ok() && val == 0
    }

    /// 用系统默认浏览器打开 http/https URL（拒绝 file: 等其他协议）
    pub fn open_url(url: &str) {
        use windows::core::HSTRING;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        if !super::is_web_url(url) {
            eprintln!("[byte-pass] 拒绝打开非 http(s) 链接：{url}");
            return;
        }
        let hs = HSTRING::from(url);
        unsafe {
            let _ = ShellExecuteW(None, windows::core::w!("open"), &hs, None, None, SW_SHOWNORMAL);
        }
    }

    /// 用系统默认程序打开本地路径（数据目录等）
    pub fn open_path(path: &str) {
        use windows::core::HSTRING;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let hs = HSTRING::from(path);
        unsafe {
            let _ = ShellExecuteW(None, windows::core::w!("open"), &hs, None, None, SW_SHOWNORMAL);
        }
    }

    /// 本进程持有的单实例互斥体句柄（存整数避免 HANDLE 的平台线程安全约束）。
    /// 句柄故意不关闭，确保命名内核对象在本进程整个生命周期内一直存在。
    static INSTANCE_MUTEX: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

    /// 单实例闸门：抢到命名互斥体返回 true；已有实例则尝试唤醒它并返回 false。
    pub fn single_instance() -> bool {
        unsafe {
            let mutex = match CreateMutexW(None, false, w!("Local\\byte-pass-desktop-gpui")) {
                Ok(handle) => handle,
                Err(e) => {
                    // 无法确认互斥体状态时宁可拒绝启动，也不冒险放行第二个实例。
                    eprintln!("[byte-pass] 单实例互斥体创建失败，拒绝启动：{e}");
                    return false;
                }
            };
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(mutex);
                // 主窗口标题固定是 byte-pass（快速搜索/添加等独立窗口标题不同，不会误中）
                if let Ok(other) = FindWindowW(PCWSTR::null(), w!("byte-pass")) {
                    // 已有实例可能被最小化或藏进托盘，先恢复显示再置前
                    show(other.0 as Hwnd, true);
                }
                return false;
            }
            let _ = INSTANCE_MUTEX.set(mutex.0 as usize);
            true
        }
    }
}

#[cfg(windows)]
pub use imp::*;

// ===== 其它平台：空实现 =====
#[cfg(not(windows))]
mod stub {
    use super::{NativeEvent, WinRect};

    pub struct Native;

    impl Native {
        pub fn start(_: impl FnMut(NativeEvent) + Send + 'static) -> Option<Native> {
            None
        }
        pub fn hwnd(&self) -> isize {
            0
        }
        pub fn set_tray(&self, _: Option<(u32, u32, Vec<u8>)>) {}
        pub fn remove_tray(&self) {}
    }

    pub fn hwnd_of(_: &gpui::Window) -> isize {
        0
    }
    pub fn set_ime_enabled(_: isize, _: bool) {}
    pub fn set_topmost(_: isize, _: bool) {}
    pub fn set_click_through(_: isize, _: bool) {}
    pub fn show(_: isize, _: bool) {}
    pub fn hide(_: isize) {}
    pub fn toggle_maximize(_: isize) {}
    pub fn is_visible(_: isize) -> bool {
        false
    }
    pub fn rect(_: isize) -> Option<WinRect> {
        None
    }
    pub fn set_rect(_: isize, _: WinRect) {}
    pub fn make_frameless(_: isize, _: WinRect) {}
    impl Native {
        pub fn register_hotkey(&self, _: u32, _: &str) -> Result<(), String> {
            Err("仅 Windows 支持全局快捷键".into())
        }
        pub fn unregister_hotkey(&self, _: u32) {}
    }
    /// 把 Windows Hello / 凭据验证弹窗（CredentialUIBroker）提到最前：
    /// 它不带属主窗口，默认落在主窗口后面，用户看不见
    pub fn raise_credential_dialog() {
        use windows::core::BOOL;
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowTextW, IsWindowVisible, SetForegroundWindow,
            SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
        };
        unsafe extern "system" fn enum_proc(
            hwnd: windows::Win32::Foundation::HWND,
            _l: windows::Win32::Foundation::LPARAM,
        ) -> BOOL {
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() {
                    return BOOL(1);
                }
                let mut cls = [0u16; 64];
                let n = GetClassNameW(hwnd, &mut cls);
                let cls = String::from_utf16_lossy(&cls[..n as usize]);
                let mut title = [0u16; 128];
                let m = GetWindowTextW(hwnd, &mut title);
                let title = String::from_utf16_lossy(&title[..m as usize]);
                let hit = cls.contains("Credential")
                    || cls.contains("CredUI")
                    || title.contains("安全")
                    || title.contains("Security")
                    || title.contains("Hello");
                if hit {
                    let _ = SetWindowPos(
                        hwnd,
                        Some(HWND_TOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                    );
                    let _ = SetWindowPos(
                        hwnd,
                        Some(HWND_NOTOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE,
                    );
                    let _ = SetForegroundWindow(hwnd);
                }
            }
            BOOL(1)
        }
        unsafe {
            let _ = EnumWindows(Some(enum_proc), windows::Win32::Foundation::LPARAM(0));
        }
    }

    /// 非 Windows 无凭据弹窗
    pub fn credential_dialog_pids() -> Vec<u32> {
        Vec::new()
    }

    /// 非 Windows 无凭据弹窗
    pub fn raise_new_credential_dialog(_known: &[u32]) {}

    /// 系统是否为深色模式（读 HKCU ...\Personalize\AppsUseLightTheme，0 = 深色）
    pub fn system_is_dark() -> bool {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
        };
        let mut val = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut val as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        ok.is_ok() && val == 0
    }

    /// 用系统默认浏览器打开 http/https URL
    pub fn open_url(url: &str) {
        if !super::is_web_url(url) {
            return;
        }
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }

    /// 用系统默认程序打开本地路径
    pub fn open_path(path: &str) {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }

    pub fn single_instance() -> bool {
        true
    }
}

/// 仅允许 http / https（避免条目 URL 触发 file: 等本地协议）
pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

#[cfg(test)]
mod tests {
    use super::is_web_url;

    #[test]
    fn url_scheme_allow_list() {
        assert!(is_web_url("https://example.com"));
        assert!(is_web_url("http://example.com"));
        assert!(!is_web_url("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_web_url("javascript:alert(1)"));
        assert!(!is_web_url("mailto:a@b.c"));
        assert!(!is_web_url(""));
    }

    #[cfg(windows)]
    #[test]
    fn single_instance_rejects_second_process() {
        if std::env::var_os("BP_INSTANCE_PROBE_CHILD").is_some() {
            return;
        }
        // 首次调用：本进程持有命名互斥体；再次调用：同一命名对象已存在，必须拒绝。
        assert!(super::single_instance(), "首个实例应成功取得单实例互斥体");
        assert!(!super::single_instance(), "重复启动应被单实例闸门拒绝");
        // 再起一个真实子进程，验证跨进程同样被拒绝（而不是只在同一进程内生效）。
        let exe = std::env::current_exe().expect("无法定位当前测试进程");
        let status = std::process::Command::new(exe)
            .args([
                "--exact",
                "win32::tests::single_instance_child_probe",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("BP_INSTANCE_PROBE_CHILD", "1")
            .status()
            .expect("无法启动单实例探针子进程");
        assert!(status.success(), "已有实例运行时，第二进程必须被拒绝并退出");
    }

    #[cfg(windows)]
    #[test]
    fn single_instance_child_probe() {
        if std::env::var_os("BP_INSTANCE_PROBE_CHILD").is_none() {
            return;
        }
        assert!(!super::single_instance(), "子进程不应取得已被父进程持有的单实例互斥体");
    }
}
