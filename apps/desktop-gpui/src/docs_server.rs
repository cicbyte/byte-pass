//! docs_server —— 本地静态服务：把 VitePress 构建产物（apps/docs/.vitepress/dist，
//! 构建时拷到 exe 旁 docs/）按站点配置的 `/docs/` 基路径交给内嵌 WebView2 / 浏览器。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const PORT: u16 = 8767;
const BASE: &str = "/docs/";
/// 服务线程轮询「是否该退出」的间隔（关闭内置文档后最多这么久释放端口）
const SHUTDOWN_POLL: Duration = Duration::from_millis(200);

struct Running {
    port: u16,
    shutdown: Arc<AtomicBool>,
}

static RUNNING: OnceLock<Mutex<Option<Running>>> = OnceLock::new();

/// VitePress 构建产物目录：优先 exe 旁的 `docs/`（发布包随附），开发构建回落到源码树。
pub fn docs_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("docs");
            if bundled.join("index.html").exists() {
                return bundled;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/.vitepress/dist")
}

/// 确保服务在跑；返回基址（如 `http://127.0.0.1:8767/docs/`）。构建产物缺失返回 None。
/// 绑定失败（端口被占）返回 None，下次调用自动重试——绝不标记「在跑」却没真在服务。
pub fn ensure_running() -> Option<String> {
    let root = docs_root();
    if !root.join("index.html").exists() {
        return None;
    }
    let cell = RUNNING.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().ok()?;
    if guard.is_none() {
        // 同步绑定：成功才把服务线程拉起来
        let listener = match tiny_http::Server::http(format!("127.0.0.1:{PORT}")) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[byte-pass] 文档服务绑定 {PORT} 失败（下次调用重试）：{e}");
                return None;
            }
        };
        let shutdown = Arc::new(AtomicBool::new(false));
        let shutdown2 = shutdown.clone();
        std::thread::spawn(move || serve(listener, root, shutdown2));
        *guard = Some(Running { port: PORT, shutdown });
    }
    Some(format!("http://127.0.0.1:{PORT}{BASE}"))
}

/// 停止文档服务（用户关闭「内置文档」时调用）。服务线程在一个轮询周期内退出并释放端口，
/// 之后再次调用 [`ensure_running`] 会重新绑定启动；没在跑时什么也不做。
pub fn stop() {
    if let Some(cell) = RUNNING.get() {
        if let Ok(mut guard) = cell.lock() {
            if let Some(running) = guard.take() {
                running.shutdown.store(true, Ordering::SeqCst);
            }
        }
    }
}

/// 文档服务是否在跑（关闭功能后用于确认已停，不代表端口一定已释放）
#[allow(dead_code)] // 目前只有单测在用；留给需要诊断服务状态的界面
pub fn is_running() -> bool {
    RUNNING.get().and_then(|c| c.lock().ok()).is_some_and(|g| g.is_some())
}

/// 打开文档站首页；产物未构建返回错误说明
pub fn open_docs() -> Result<String, String> {
    match ensure_running() {
        Some(base) => {
            crate::win32::open_url(&base);
            Ok(format!("文档站在浏览器打开：{base}"))
        }
        None => Err("文档未构建：在 apps/docs 执行 `pnpm build` 后重新 cargo build".into()),
    }
}

/// 打开某一页（如 `guide` / `cli` / `sync`）
pub fn open_page(page: &str) -> Result<String, String> {
    match ensure_running() {
        Some(base) => {
            let url = format!("{base}{page}.html");
            crate::win32::open_url(&url);
            Ok(format!("已在浏览器打开：{url}"))
        }
        None => Err("文档未构建：在 apps/docs 执行 `pnpm build` 后重新 cargo build".into()),
    }
}

fn serve(listener: tiny_http::Server, root: PathBuf, shutdown: Arc<AtomicBool>) {
    eprintln!("[byte-pass] 文档服务已启动: http://127.0.0.1:{PORT}{BASE}");
    // 带超时地等请求：stop() 置位后最多一个轮询周期就能退出并释放端口，
    // 而不是阻塞到下一个请求到来才检查退出标志
    while !shutdown.load(Ordering::SeqCst) {
        match listener.recv_timeout(SHUTDOWN_POLL) {
            Ok(Some(request)) => respond(request, &root),
            Ok(None) => {}
            Err(e) => {
                eprintln!("[byte-pass] 文档服务异常退出：{e}");
                break;
            }
        }
    }
    eprintln!("[byte-pass] 文档服务已停止");
    drop(listener);
    // 退出前清掉自己的「在跑」标记（stop() 已清过则无事发生），
    // 只认自己那个 shutdown 标志——不能误清期间刚起的新服务
    if let Some(cell) = RUNNING.get() {
        if let Ok(mut guard) = cell.lock() {
            if guard.as_ref().is_some_and(|r| Arc::ptr_eq(&r.shutdown, &shutdown)) {
                *guard = None;
            }
        }
    }
}

/// 处理一个请求：解析路径 → 读文件 → 带Content-Type 回包
fn respond(request: tiny_http::Request, root: &Path) {
    let url = request.url().to_string();
    let path = url.split('?').next().unwrap_or("/");
    let rel = path.strip_prefix(BASE).or_else(|| path.strip_prefix("/docs")).unwrap_or("");
    let rel = rel.trim_start_matches('/');
    let mut file = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if rel.is_empty() || rel.ends_with('/') {
        file = file.join("index.html");
    }
    // 目录补 index.html；无扩展名补 .html（美化链接）；防目录穿越
    if file.is_dir() {
        file = file.join("index.html");
    }
    if file.extension().is_none() {
        file.set_extension("html");
    }
    if !file.starts_with(root) {
        let _ = request.respond(tiny_http::Response::empty(403));
        return;
    }
    match std::fs::read(&file) {
        Ok(data) => {
            let ctype = content_type(&file);
            let resp = tiny_http::Response::from_data(data).with_header(
                tiny_http::Header::from_bytes(&b"Content-Type"[..], ctype.as_bytes()).unwrap(),
            );
            let _ = request.respond(resp);
        }
        Err(_) => {
            let _ = request.respond(tiny_http::Response::empty(404));
        }
    }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        _ => "application/octet-stream",
    }
}

/// 测试辅助：解析请求路径到磁盘文件
#[allow(dead_code)]
fn map_file(root: &Path, url_path: &str) -> Option<PathBuf> {
    let rel = url_path.strip_prefix(BASE)?;
    let mut file = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if rel.is_empty() || rel.ends_with('/') {
        file = file.join("index.html");
    }
    if file.is_dir() {
        file = file.join("index.html");
    }
    file.starts_with(root).then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_docs_urls_to_files() {
        let root = PathBuf::from("/site/docs");
        assert_eq!(
            map_file(&root, "/docs/"),
            Some(PathBuf::from("/site/docs").join("index.html"))
        );
        assert_eq!(
            map_file(&root, "/docs/guide.html"),
            Some(PathBuf::from("/site/docs").join("guide.html"))
        );
        assert_eq!(map_file(&root, "/other"), None);
    }

    #[test]
    fn docs_root_exists() {
        let root = docs_root();
        let idx = root.join("index.html");
        assert!(idx.exists(), "missing {}", idx.display());
    }

    #[test]
    fn server_serves_index() {
        let base = ensure_running().expect("server should start");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let mut stream = std::net::TcpStream::connect("127.0.0.1:8767").expect("connect");
        use std::io::{Read as _, Write as _};
        stream
            .write_all(b"GET /docs/ HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut buf = String::new();
        stream.read_to_string(&mut buf).unwrap();
        assert!(buf.contains("200"), "resp: {}", &buf[..buf.len().min(200)]);
        assert!(base.contains("/docs/"));

        // 关闭「内置文档」：stop() 后服务线程应在一个轮询周期内退出并释放端口，
        // 之后重新开启（再次 ensure_running）必须能重新绑定，而不是被旧线程占着端口
        assert!(is_running());
        stop();
        assert!(!is_running());
        let mut freed = false;
        for _ in 0..50 {
            if std::net::TcpListener::bind("127.0.0.1:8767").is_ok() {
                freed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(freed, "stop() 后文档服务应及时释放端口");
        let again = ensure_running().expect("server should restart after stop");
        assert!(again.contains("/docs/"));
    }

    #[test]
    fn content_types_cover_vitepress_assets() {
        assert_eq!(content_type(Path::new("a.html")), "text/html; charset=utf-8");
        assert_eq!(content_type(Path::new("a.woff2")), "font/woff2");
        assert_eq!(content_type(Path::new("a.js")), "text/javascript; charset=utf-8");
    }
}
