//! 局域网同步命令：启动/停止服务器、获取配对 QR 码

use crate::state::{AppState, SyncServerHandle};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::ApiResponse;

#[derive(Serialize)]
pub struct SyncStatus {
    pub running: bool,
    pub port: u16,
    pub local_ip: Option<String>,
    pub vault_name: String,
    pub paired_devices: Vec<crate::sync_server::PairedDevice>,
}

#[derive(Serialize)]
pub struct PairingQR {
    /// QR 码内容 URI（移动端扫码配对）
    pub qr_data: String,
    /// 可读格式（供 UI 展示 IP 和端口）
    pub host: String,
    pub port: u16,
    /// 6 位数字配对码（人类可核对）
    pub code: String,
}

/// 启动局域网同步服务器
#[tauri::command]
pub async fn start_sync(
    app: tauri::AppHandle,
    port: Option<u16>,
) -> ApiResponse<SyncStatus> {
    use tauri::Manager;
    let state = app.state::<AppState>();

    // 已在运行则返回当前状态
    {
        let sync = match state.sync_server.lock() {
            Ok(s) => s,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        if let Some(handle) = sync.as_ref() {
            if !handle.shutdown.load(Ordering::SeqCst) {
                return get_status_internal(&app);
            }
        }
    }

    let port = port.unwrap_or(8765);
    let server = Arc::new(crate::sync_server::SyncServer::new());
    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let server_clone = server.clone();
    let app_clone = app.clone();
    let shutdown_clone = shutdown_flag.clone();

    // 启动服务器线程
    let handle = std::thread::spawn(move || {
        // 设置关闭信号
        // tiny_http 是阻塞的，用 shutdown flag 控制循环退出
        let s = server_clone;
        let a = app_clone;
        let port_actual = port;
        let _ = crate::sync_server::start_sync_server_with_shutdown(
            s, a, port_actual, shutdown_clone,
        );
    });

    // 保存句柄
    {
        let mut sync = match state.sync_server.lock() {
            Ok(s) => s,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        *sync = Some(SyncServerHandle {
            port,
            shutdown: shutdown_flag,
        });
    }

    // 等待启动
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    get_status_internal(&app)
}

/// 停止同步服务器
#[tauri::command]
pub fn stop_sync(state: tauri::State<'_, AppState>) -> ApiResponse<()> {
    let mut sync = match state.sync_server.lock() {
        Ok(s) => s,
        Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
    };
    if let Some(handle) = sync.as_ref() {
        handle.shutdown.store(true, Ordering::SeqCst);
    }
    *sync = None;
    ApiResponse::ok(())
}

/// 获取同步状态
#[tauri::command]
pub fn get_sync_status(app: tauri::AppHandle) -> ApiResponse<SyncStatus> {
    get_status_internal(&app)
}

fn get_status_internal(app: &tauri::AppHandle) -> ApiResponse<SyncStatus> {
    use tauri::Manager;
    let state = app.state::<AppState>();

    let (running, port) = {
        let sync = match state.sync_server.lock() {
            Ok(s) => s,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        match sync.as_ref() {
            Some(h) => (!h.shutdown.load(Ordering::SeqCst), h.port),
            None => (false, 0),
        }
    };

    let vault_name = {
        let v = match state.vault.lock() {
            Ok(v) => v,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        if v.is_locked { String::new() } else { v.vault_name.clone() }
    };

    let local_ip = crate::sync_server::get_local_ip()
        .map(|ip| ip.to_string());

    // 配对设备信息（简化：从 sync_server 取，这里先返回空）
    let paired_devices = Vec::new();

    ApiResponse::ok(SyncStatus {
        running,
        port,
        local_ip,
        vault_name,
        paired_devices,
    })
}

/// 获取配对 QR 码数据
#[tauri::command]
pub fn get_pairing_qr(app: tauri::AppHandle) -> ApiResponse<PairingQR> {
    use tauri::Manager;
    let state = app.state::<AppState>();

    let sync = match state.sync_server.lock() {
        Ok(s) => s,
        Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
    };

    let handle = match sync.as_ref() {
        Some(h) if !h.shutdown.load(Ordering::SeqCst) => h,
        _ => return ApiResponse::err("同步服务器未运行，请先启动".to_string()),
    };

    let port = handle.port;
    let local_ip = crate::sync_server::get_local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let server = crate::sync_server::SyncServer::new();
    let qr_data = server.pairing_qr_data(&local_ip, port);

    // 从配对密钥派生 6 位数字码（供目视核对）
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let mut mac = Hmac::<Sha256>::new_from_slice(b"pairing-code")
        .expect("HMAC init");
    mac.update(&server.pairing_key);
    let digest = mac.finalize().into_bytes();
    let code = format!(
        "{:02}{:02}{:02}{:02}{:02}{:02}",
        digest[0] % 10, digest[1] % 10, digest[2] % 10,
        digest[3] % 10, digest[4] % 10, digest[5] % 10,
    );

    ApiResponse::ok(PairingQR {
        qr_data,
        host: local_ip,
        port,
        code,
    })
}
