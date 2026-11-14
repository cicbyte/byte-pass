//! webview —— 文档站内嵌浏览器（wry / WebView2 子窗口）。
//!
//! GPUI 无 webview，文档页把 wry 的子窗口盖到内容面板上（与 Tauri 版 iframe 同体验）。
//!
//! **关键设计**：WebView2 的创建/维护全部放在独立线程（自带消息泵）——
//! 在 UI 线程创建会触发重入消息泵，把 gpui 的异步任务在渲染期调度进来，
//! 造成 App 双重借用 panic。主线程只经 channel 发命令。
//! 坐标是物理像素（子窗口相对父窗口客户区）。

use std::num::NonZeroIsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::Duration;

use raw_window_handle::{HasWindowHandle, HandleError, RawWindowHandle, WindowHandle};

struct HwndParent(crate::win32::Hwnd);

impl HasWindowHandle for HwndParent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let Some(v) = NonZeroIsize::new(self.0) else {
            return Err(HandleError::Unavailable);
        };
        let raw = raw_window_handle::Win32WindowHandle::new(v);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(raw)) })
    }
}

enum Cmd {
    /// 显示（首次即创建）到指定物理像素矩形
    Place { rect: (i32, i32, i32, i32), url: String },
    /// 预热：后台创建并加载好，保持隐藏（消除进文档页时的白闪）
    Prewarm { url: String },
    Hide,
    /// 同步深浅主题到 VitePress（documentElement class + localStorage）
    Theme(bool),
    /// 关闭内置文档：销毁内嵌浏览器并结束工作线程（释放 WebView2 资源）
    Shutdown,
}

/// 当前深浅（创建 webview 时也按它注入）
static THEME_DARK: AtomicBool = AtomicBool::new(true);

/// 停靠位置（屏幕外、可见、持续渲染——进文档页只是移入，无隐藏→显示的合成顿挫）
fn parked_rect() -> (i32, i32, i32, i32) {
    (-4000, 0, 800, 600)
}

static TX: Mutex<Option<Sender<Cmd>>> = Mutex::new(None);
static FAILED: AtomicBool = AtomicBool::new(false);

/// 创建失败（如 WebView2 运行时缺失）——调用方回退到引导页
pub fn is_unavailable() -> bool {
    FAILED.load(Ordering::SeqCst)
}

fn send(cmd: Cmd) {
    if let Ok(tx) = TX.lock() {
        if let Some(tx) = tx.as_ref() {
            let _ = tx.send(cmd);
        }
    }
}

fn ensure_worker(hwnd: crate::win32::Hwnd) {
    let Ok(mut guard) = TX.lock() else { return; };
    if guard.is_some() || FAILED.load(Ordering::SeqCst) {
        return;
    }
    let (tx, rx) = channel();
    if std::thread::Builder::new()
        .name("bp-docs-webview".into())
        .spawn(move || worker(hwnd, rx))
        .is_err()
    {
        FAILED.store(true, Ordering::SeqCst);
        return;
    }
    *guard = Some(tx);
}

/// 显示（或移动）文档 webview 到给定物理像素矩形；首次调用时创建
pub fn place(hwnd: crate::win32::Hwnd, rect: (i32, i32, i32, i32), url: &str) {
    if is_unavailable() {
        return;
    }
    ensure_worker(hwnd);
    send(Cmd::Place { rect, url: url.to_string() });
}

/// 隐藏（保留实例，切回文档页时复用）
pub fn hide() {
    send(Cmd::Hide);
}

/// 预热文档 webview（启动时调用：后台创建 + 加载，进文档页即显）
pub fn prewarm(hwnd: crate::win32::Hwnd, url: &str) {
    if is_unavailable() {
        return;
    }
    ensure_worker(hwnd);
    send(Cmd::Prewarm { url: url.to_string() });
}

/// 关闭内置文档时调用：销毁内嵌浏览器、结束工作线程；之后再次 place/prewarm 会重新拉起
pub fn shutdown() {
    send(Cmd::Shutdown);
    // 丢掉发送端：工作线程收到 Shutdown 后退出；下次 ensure_worker 才会重新建线程
    if let Ok(mut guard) = TX.lock() {
        *guard = None;
    }
}

/// 应用主题切换（壳层 retheme 时调用）
pub fn set_theme(dark: bool) {
    THEME_DARK.store(dark, Ordering::SeqCst);
    send(Cmd::Theme(dark));
}

/// 注入 VitePress 明暗的脚本
fn theme_js(dark: bool) -> String {
    format!(
        "try{{localStorage.setItem('vitepress-theme-appearance','{}');document.documentElement.classList.toggle('dark',{});}}catch(e){{}}",
        if dark { "dark" } else { "light" },
        dark
    )
}

fn rect_of((x, y, w, h): (i32, i32, i32, i32)) -> wry::Rect {
    wry::Rect {
        position: wry::dpi::PhysicalPosition::new(x, y).into(),
        size: wry::dpi::PhysicalSize::new(w.max(1), h.max(1)).into(),
    }
}

/// webview 工作线程：自己的消息泵 + 命令循环
fn worker(hwnd: crate::win32::Hwnd, rx: Receiver<Cmd>) {
    let mut webview: Option<wry::WebView> = None;
    let mut visible = false;
    let mut last_rect = (0, 0, 0, 0);
    loop {
        pump_messages();
        match rx.recv_timeout(Duration::from_millis(30)) {
            Ok(Cmd::Place { rect, url }) => {
                if webview.is_none() {
                    let parent = HwndParent(hwnd);
                    match wry::WebViewBuilder::new()
                        .with_url(&url)
                        .with_bounds(rect_of(rect))
                        .with_focused(false)
                        .build_as_child(&parent)
                    {
                        Ok(wv) => {
                            let _ = wv.evaluate_script(&theme_js(THEME_DARK.load(Ordering::SeqCst)));
                            webview = Some(wv);
                            visible = true;
                            last_rect = rect;
                        }
                        Err(e) => {
                            eprintln!("[byte-pass] 文档内嵌浏览器创建失败：{e}");
                            FAILED.store(true, Ordering::SeqCst);
                            return;
                        }
                    }
                } else if let Some(wv) = webview.as_ref() {
                    if last_rect != rect {
                        if wv.set_bounds(rect_of(rect)).is_ok() {
                            last_rect = rect;
                        }
                    }
                    visible = true;
                }
            }
            Ok(Cmd::Prewarm { url }) => {
                if webview.is_none() {
                    let parent = HwndParent(hwnd);
                    match wry::WebViewBuilder::new()
                        .with_url(&url)
                        .with_bounds(rect_of(parked_rect()))
                        .with_focused(false)
                        .build_as_child(&parent)
                    {
                        Ok(wv) => {
                            let _ = wv.evaluate_script(&theme_js(THEME_DARK.load(Ordering::SeqCst)));
                            webview = Some(wv);
                            visible = true;
                            last_rect = parked_rect();
                        }
                        Err(e) => {
                            eprintln!("[byte-pass] 文档内嵌浏览器预热失败：{e}");
                            FAILED.store(true, Ordering::SeqCst);
                            return;
                        }
                    }
                }
            }
            Ok(Cmd::Hide) => {
                // 移回屏幕外持续渲染，下次移入即显（不走隐藏→显示）
                if visible {
                    if let Some(wv) = webview.as_ref() {
                        let _ = wv.set_bounds(rect_of(parked_rect()));
                        last_rect = parked_rect();
                    }
                    visible = false;
                }
            }
            Ok(Cmd::Theme(dark)) => {
                if let Some(wv) = webview.as_ref() {
                    let _ = wv.evaluate_script(&theme_js(dark));
                }
            }
            Ok(Cmd::Shutdown) => {
                // 先销毁 WebView2 子窗口，再把销毁过程投递的窗口消息泵干净，然后退出线程
                webview = None;
                for _ in 0..10 {
                    pump_messages();
                    std::thread::sleep(Duration::from_millis(5));
                }
                break;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// 泵掉本线程的 Win32 消息（WebView2 需要）
fn pump_messages() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, PeekMessageW, TranslateMessage, PM_REMOVE, MSG,
        };
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
