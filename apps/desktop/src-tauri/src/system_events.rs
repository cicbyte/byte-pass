//! 系统事件监听：锁屏 / 睡眠时自动锁定保险库
//!
//! 仅 Windows。实现方式：后台线程创建一个 message-only 窗口，
//! - WTSRegisterSessionNotification 监听会话锁定（Win+L / 自动锁屏）
//! - WM_POWERBROADCAST 监听睡眠挂起与恢复（恢复时兜底再锁一次）
//! 触发即锁定 Rust 状态并广播（隐藏 quick 窗口、通知主窗口）。

#[cfg(windows)]
mod imp {
    use std::sync::OnceLock;

    static APP: OnceLock<tauri::AppHandle> = OnceLock::new();

    // 消息常量（避免为少量常量开启额外 feature，直接按 Win32 SDK 值定义）
    const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
    const WTS_SESSION_LOCK: usize = 0x7;
    const WM_POWERBROADCAST: u32 = 0x0218;
    const PBT_APMSUSPEND: usize = 0x4;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x12;

    fn lock_now(reason: &str) {
        use tauri::Manager;
        if let Some(app) = APP.get() {
            eprintln!("[byte-pass] {}，自动锁定保险库", reason);
            app.state::<crate::state::AppState>().lock();
            crate::broadcast_lock(app);
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: windows::Win32::Foundation::HWND,
        msg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows::Win32::Foundation::LRESULT {
        match msg {
            m if m == WM_WTSSESSION_CHANGE && wparam.0 == WTS_SESSION_LOCK => {
                lock_now("系统锁屏");
            }
            m if m == WM_POWERBROADCAST
                && (wparam.0 == PBT_APMSUSPEND || wparam.0 == PBT_APMRESUMEAUTOMATIC) =>
            {
                // 挂起与恢复都锁：挂起消息可能因时序错过，恢复时兜底
                lock_now(if wparam.0 == PBT_APMSUSPEND { "系统睡眠" } else { "系统唤醒" });
            }
            _ => {}
        }
        windows::Win32::UI::WindowsAndMessaging::DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    /// 启动监听线程（幂等，重复调用只保留首个 AppHandle）
    pub fn spawn_system_lock_watcher(app: tauri::AppHandle) {
        let _ = APP.set(app);
        std::thread::spawn(|| unsafe {
            use windows::core::w;
            use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
            use windows::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows::Win32::System::RemoteDesktop::{
                NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification,
            };
            use windows::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
                RegisterClassW, WNDCLASSW,
            };

            let hinstance = match GetModuleHandleW(None) {
                Ok(h) => h,
                Err(_) => {
                    eprintln!("[byte-pass] 系统锁屏监听启动失败：无法获取模块句柄");
                    return;
                }
            };

            let class_name = w!("byte_pass_lock_watcher");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                eprintln!("[byte-pass] 系统锁屏监听启动失败：窗口类注册失败");
                return;
            }

            // message-only 窗口：不显示、不接收输入，仅收消息
            let hwnd = CreateWindowExW(
                Default::default(),
                class_name,
                w!("byte_pass_lock_watcher"),
                Default::default(),
                0, 0, 0, 0,
                Some(HWND_MESSAGE),
                None,
                Some(HINSTANCE(hinstance.0)),
                None,
            );
            let Ok(hwnd) = hwnd else {
                eprintln!("[byte-pass] 系统锁屏监听启动失败：窗口创建失败");
                return;
            };

            if WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION).is_err() {
                eprintln!("[byte-pass] 警告：会话通知注册失败，锁屏联动不可用（睡眠联动仍有效）");
            }

            let mut msg = MSG::default();
            // 标准消息循环（线程随进程退出）
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = DispatchMessageW(&msg);
            }
            let _ = (hwnd, WPARAM(0), LPARAM(0), LRESULT(0));
        });
    }
}

#[cfg(windows)]
pub use imp::spawn_system_lock_watcher;

#[cfg(not(windows))]
/// 非 Windows 平台暂无实现（macOS/Linux 需各自系统 API），空实现占位
pub fn spawn_system_lock_watcher(_app: tauri::AppHandle) {}
