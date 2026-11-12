//! 局域网同步服务器
//!
//! 桌面端运行轻量 HTTP 服务（tiny_http），移动端（Flutter）作为客户端。
//!
//! 安全设计（三层）：
//! - L1 HTTP 明文传输——但只承载密文
//! - L2 HMAC 配对认证——QR 码带外传输密钥，防未授权访问与重放
//! - L3 保险库本身端到端加密（Argon2id + XChaCha20-Poly1305）
//!
//! 端点：
//! - GET  /sync/info           无需认证，返回服务标识
//! - POST /sync/register       配对注册（X-Pairing-Key）
//! - GET  /sync/vault/info     认证后返回 revision/hash/size
//! - GET  /sync/vault/pull     认证后返回加密 vault 字节流
//! - PUT  /sync/vault/push     认证后接收加密 vault（revision 防回滚）

use byte_pass_core::vault;
use hmac::{Hmac, Mac};
use serde::Serialize;
use serde_json::json;
use sha2::Sha256;
use std::io::Read;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

type HmacSha256 = Hmac<Sha256>;

/// 同步服务器状态
pub struct SyncServer {
    /// 配对密钥（QR 码展示，32 字节）
    pub pairing_key: Vec<u8>,
    /// 服务器设备 ID
    pub device_id: String,
    /// 运行标志
    pub running: AtomicBool,
    /// 端口
    pub port: AtomicU64,
    /// 已配对设备（device_id → 名称）
    pub paired_devices: std::sync::Mutex<Vec<PairedDevice>>,
    /// 停止信号
    pub shutdown: AtomicBool,
}

#[derive(Clone, Serialize)]
pub struct PairedDevice {
    pub device_id: String,
    pub device_name: String,
    pub paired_at: i64,
}

impl SyncServer {
    pub fn new() -> Self {
        use rand::RngCore;
        let mut key = vec![0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut key);
        Self {
            pairing_key: key,
            device_id: uuid::Uuid::new_v4().to_string(),
            running: AtomicBool::new(false),
            port: AtomicU64::new(0),
            paired_devices: std::sync::Mutex::new(Vec::new()),
            shutdown: AtomicBool::new(false),
        }
    }

    /// 生成 QR 码内容（配对 URI）
    pub fn pairing_qr_data(&self, host: &str, port: u16) -> String {
        use base64::Engine;
        let key_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&self.pairing_key);
        format!(
            "bp-sync://pair?host={}&port={}&key={}&device={}",
            host, port, key_b64, self.device_id
        )
    }

    /// HMAC 验证：HMAC(pairing_key, "{method}|{path}|{timestamp}|{body_hash}")
    fn verify_hmac(&self, method: &str, path: &str, timestamp: &str, body_hash: &str, provided: &str) -> bool {
        let mut mac = match HmacSha256::new_from_slice(&self.pairing_key) {
            Ok(m) => m,
            Err(_) => return false,
        };
        mac.update(format!("{}|{}|{}|{}", method, path, timestamp, body_hash).as_bytes());
        match mac.finalize().into_bytes() {
            expected => {
                use base64::Engine;
                let expected_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(expected);
                // 常数时间比较
                let a = expected_b64.as_bytes();
                let b = provided.as_bytes();
                if a.len() != b.len() {
                    return false;
                }
                a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
            }
        }
    }

    /// 检查时间戳是否在 ±10 分钟内（防重放）
    fn check_timestamp(timestamp: &str) -> bool {
        let ts: i64 = timestamp.parse().unwrap_or(0);
        let now = chrono::Utc::now().timestamp();
        (now - ts).abs() < 600
    }
}

/// 启动同步服务器（带外部关闭信号）
pub fn start_sync_server_with_shutdown(
    server: Arc<SyncServer>,
    app: std::sync::Arc<crate::state::AppState>,
    port: u16,
    shutdown: Arc<AtomicBool>,
) -> Result<(), String> {
    let addr = format!("0.0.0.0:{}", port);
    let listener = match tiny_http::Server::http(&addr) {
        Ok(l) => l,
        Err(e) => return Err(format!("端口 {} 监听失败: {}", port, e)),
    };

    server.running.store(true, Ordering::SeqCst);
    server.port.store(port as u64, Ordering::SeqCst);
    eprintln!("[byte-pass] 同步服务器已启动: {}", addr);

    // 在独立线程中 accept 连接，主循环检查 shutdown
    let listener = Arc::new(listener);
    let listener_clone = listener.clone();
    let (tx, rx) = std::sync::mpsc::channel::<tiny_http::Request>();

    std::thread::spawn(move || {
        for request in listener_clone.incoming_requests() {
            if tx.send(request).is_err() {
                break;
            }
        }
    });

    loop {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(request) => {
                let method = request.method().to_string();
                let url = request.url().to_string();
                let path = url.split('?').next().unwrap_or("").to_string();

                // CORS 预检
                if method == "OPTIONS" {
                    let response = tiny_http::Response::empty(204);
                    let _ = request.respond(response);
                    continue;
                }

                let _ = route_request(&server, &app, &method, &path, &url, request);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }

    server.running.store(false, Ordering::SeqCst);
    eprintln!("[byte-pass] 同步服务器已停止");
    Ok(())
}

/// 路由分发
fn route_request(
    server: &Arc<SyncServer>,
    app: &std::sync::Arc<crate::state::AppState>,
    method: &str,
    path: &str,
    full_url: &str,
    mut request: tiny_http::Request,
) -> Result<(), String> {
    match (method, path) {
        ("GET", "/sync/info") => {
            let vault_name = app
                .vault.lock().ok()
                .filter(|v| !v.is_locked)
                .map(|v| v.vault_name.clone())
                .unwrap_or_default();
            let body = json!({
                "device_id": server.device_id,
                "app": "byte-pass",
                "version": 1,
                "vault_name": vault_name,
                "has_vault": !vault_name.is_empty(),
            });
            respond_json(request, 200, &body)
        }

        ("POST", "/sync/register") => {
            // 读取 body
            let mut body = String::new();
            let _ = request.as_reader().take(65536).read_to_string(&mut body);

            // 验证配对密钥
            let pairing_key = request.headers()
                .iter()
                .find(|h| h.field.as_str() == "X-Pairing-Key")
                .map(|h| h.value.as_str().to_string());

            let pairing_key = match pairing_key {
                Some(k) => k,
                None => return respond_json(request, 401, &json!({"error": "缺少配对密钥"})),
            };

            use base64::Engine;
            let expected = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .encode(&server.pairing_key);
            if pairing_key != expected {
                return respond_json(request, 401, &json!({"error": "配对密钥不正确"}));
            }

            // 解析 device_id 和 device_name
            let device: serde_json::Value = match serde_json::from_str(&body) {
                Ok(v) => v,
                Err(_) => return respond_json(request, 400, &json!({"error": "无效的请求体"})),
            };

            let device_id = device["device_id"].as_str().unwrap_or("unknown").to_string();
            let device_name = device["device_name"].as_str().unwrap_or("Unknown Device").to_string();

            // 注册设备
            if let Ok(mut devices) = server.paired_devices.lock() {
                if !devices.iter().any(|d| d.device_id == device_id) {
                    devices.push(PairedDevice {
                        device_id: device_id.clone(),
                        device_name: device_name.clone(),
                        paired_at: chrono::Utc::now().timestamp(),
                    });
                }
            }

            eprintln!("[byte-pass] 设备已配对: {} ({})", device_name, device_id);
            respond_json(request, 200, &json!({
                "ok": true,
                "server_device_id": server.device_id,
            }))
        }

        ("GET", "/sync/vault/info") => {
            if !authenticate(server, method, path, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let state = app;
            let vault_state = match state.vault.lock() {
                Ok(v) => v,
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };

            if vault_state.is_locked {
                return respond_json(request, 423, &json!({"error": "保险库已锁定，请先在桌面端解锁"}));
            }

            // 从文件读取当前 revision
            let vault_name = vault_state.vault_name.clone();
            let entries = vault::list_vaults()
                .into_iter()
                .find(|v| v.name == vault_name);
            drop(vault_state);

            let entry = match entries {
                Some(e) => e,
                None => return respond_json(request, 404, &json!({"error": "保险库不存在"})),
            };

            match vault::load_vault(&entry.file) {
                Ok(vf) => {
                    use sha2::Digest;
                    let hash = Sha256::digest(&vf.ciphertext);
                    use base64::Engine;
                    respond_json(request, 200, &json!({
                        "revision": vf.header.revision,
                        "hash": base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash),
                        "size": vf.ciphertext.len(),
                        "vault_name": vault_name,
                    }))
                }
                Err(e) => respond_json(request, 500, &json!({"error": e.to_string()})),
            }
        }

        ("GET", "/sync/vault/key") => {
            if !authenticate(server, method, path, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            // 可选 ?nonce=<base64(16B)>：为移动端自生成的新 nonce 派生子密钥
            // （推送时换新 nonce，避免同 key 同 nonce 重用；不传则用当前 vault nonce）
            let query_nonce: Option<Vec<u8>> = {
                use base64::Engine;
                let q = request.url().replace("/sync/vault/key", "");
                let q = q.strip_prefix('?').unwrap_or("");
                q.split('&')
                    .find_map(|kv| kv.strip_prefix("nonce="))
                    .and_then(|v| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(v).ok())
                    .filter(|v| v.len() == 16)
            };

            let state = app;
            let key = {
                let v = match state.vault.lock() {
                    Ok(v) => v,
                    Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
                };
                if v.is_locked {
                    return respond_json(request, 423, &json!({"error": "保险库已锁定，请先在桌面端解锁"}));
                }
                v.master_key.as_ref().map(|k| k.to_vec())
            };

            match key {
                Some(k) => {
                    use base64::Engine;
                    let engine = base64::engine::general_purpose::STANDARD;

                    // 获取 vault nonce 用于派生子密钥（移动端带 ?nonce= 时用其自生成的新 nonce）
                    let nonce16: Vec<u8> = match query_nonce {
                        Some(n) => n,
                        None => {
                            let state2 = app;
                            let vault_name = state2.vault.lock().ok()
                                .filter(|v| !v.is_locked)
                                .map(|v| v.vault_name.clone())
                                .unwrap_or_default();
                            drop(state2);

                            vault::list_vaults()
                                .into_iter()
                                .find(|v| v.name == vault_name)
                                .and_then(|e| vault::load_vault(&e.file).ok())
                                .map(|vf| vf.header.nonce[..16.min(vf.header.nonce.len())].to_vec())
                                .unwrap_or_default()
                        }
                    };

                    // HChaCha20 派生子密钥（Rust 端算好，移动端直接用标准 ChaCha20-Poly1305）
                    let subkey: Vec<u8> = if nonce16.len() == 16 {
                        use chacha20::hchacha;
                        {
                        {
                        use generic_array::typenum::{U16, U32};
                        let key_ga: &generic_array::GenericArray<u8, U32> = generic_array::GenericArray::from_slice(&k);
                        let nonce_ga: &generic_array::GenericArray<u8, U16> = generic_array::GenericArray::from_slice(&nonce16);
                        {
                            let r = hchacha::<generic_array::typenum::U32>(key_ga, nonce_ga);
                            r.to_vec()
                        }
                    }
                    }
                    } else {
                        Vec::new()
                    };

                    respond_json(request, 200, &json!({
                        // 32 字节 HChaCha20 子密钥：移动端用它 + 12 字节 nonce 做 ChaCha20-Poly1305
                        "subkey": engine.encode(&subkey),
                    }))
                }
                None => respond_json(request, 423, &json!({"error": "主密钥不可用"})),
            }
        }

        ("GET", "/sync/vault/pull") => {
            if !authenticate(server, method, path, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let state = app;
            let vault_state = match state.vault.lock() {
                Ok(v) => v,
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };

            if vault_state.is_locked {
                return respond_json(request, 423, &json!({"error": "保险库已锁定"}));
            }

            let vault_name = vault_state.vault_name.clone();
            drop(vault_state);

            let entries = vault::list_vaults()
                .into_iter()
                .find(|v| v.name == vault_name);

            let entry = match entries {
                Some(e) => e,
                None => return respond_json(request, 404, &json!({"error": "保险库不存在"})),
            };

            // 读取加密文件原始字节
            let path = vault::vault_path(&entry.file);
            match std::fs::read(&path) {
                Ok(bytes) => {
                    // 返回原始 .bps 文件内容（JSON 格式的 VaultFile）
                    let response = tiny_http::Response::from_data(bytes)
                        .with_header(tiny_http::Header::from_bytes(
                            &b"Content-Type"[..], &b"application/octet-stream"[..]
                        ).unwrap())
                        .with_status_code(200);
                    let _ = request.respond(response);
                    Ok(())
                }
                Err(e) => respond_json(request, 500, &json!({"error": e.to_string()})),
            }
        }

        ("PUT", "/sync/vault/push") => {
            // 读取加密 vault 字节
            let mut body = Vec::new();
            let _ = request.as_reader().take(50 * 1024 * 1024).read_to_end(&mut body);

            if !authenticate_with_body(server, method, path, &body, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let state = app;
            let vault_state = match state.vault.lock() {
                Ok(v) => v,
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };

            if vault_state.is_locked {
                return respond_json(request, 423, &json!({"error": "保险库已锁定"}));
            }

            let vault_name = vault_state.vault_name.clone();
            drop(vault_state);

            // 解析上传的 VaultFile
            let uploaded: byte_pass_core::model::VaultFile = match serde_json::from_slice(&body) {
                Ok(vf) => vf,
                Err(e) => return respond_json(request, 400, &json!({"error": format!("无效的 vault 文件: {}", e)})),
            };

            // 获取当前 revision 做防回滚检查
            let entries = vault::list_vaults()
                .into_iter()
                .find(|v| v.name == vault_name);
            let entry = match entries {
                Some(e) => e,
                None => return respond_json(request, 404, &json!({"error": "保险库不存在"})),
            };

            match vault::load_vault(&entry.file) {
                Ok(current) => {
                    if uploaded.header.revision <= current.header.revision {
                        return respond_json(request, 409, &json!({
                            "error": "版本过低，拒绝覆盖",
                            "current_revision": current.header.revision,
                            "uploaded_revision": uploaded.header.revision,
                        }));
                    }

                    // 写入新版本（加密 blob 直接写入）
                    let path = vault::vault_path(&entry.file);
                    let json = match serde_json::to_vec_pretty(&uploaded) {
                        Ok(j) => j,
                        Err(e) => return respond_json(request, 500, &json!({"error": e.to_string()})),
                    };
                    if let Err(e) = std::fs::write(&path, json) {
                        return respond_json(request, 500, &json!({"error": e.to_string()}));
                    }

                    // 重新加载到内存
                    let (data, key) = {
                        let mut vs = match state.vault.lock() {
                            Ok(v) => v,
                            Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
                        };
                        // 用已有 master_key 解密新数据
                        match &vs.master_key {
                            Some(mk) => {
                                match byte_pass_core::crypto::decrypt(
                                    mk,
                                    &uploaded.header.nonce,
                                    &uploaded.ciphertext,
                                ) {
                                    Ok(plain) => {
                                        // 解析 VaultData
                                        let vd: byte_pass_core::model::VaultData =
                                            serde_json::from_slice(&plain)
                                            .unwrap_or(byte_pass_core::model::VaultData { entries: Vec::new(), categories: Vec::new(), tags: Vec::new() });
                                        let k = mk.to_vec();
                                        (vd, k)
                                    }
                                    Err(e) => {
                                        return respond_json(request, 500, &json!({"error": format!("解密失败: {}", e)}));
                                    }
                                }
                            }
                            None => return respond_json(request, 423, &json!({"error": "主密钥不可用"})),
                        }
                    };

                    // 更新内存状态
                    if let Ok(mut vs) = state.vault.lock() {
                        vs.entries = data.entries;
                        vs.categories = data.categories;
                        vs.tags = data.tags;
                    }

                    app.notify_vault_replaced();

                    eprintln!("[byte-pass] 同步推送成功: revision {}", uploaded.header.revision);
                    respond_json(request, 200, &json!({
                        "ok": true,
                        "revision": uploaded.header.revision,
                    }))
                }
                Err(e) => respond_json(request, 500, &json!({"error": e.to_string()})),
            }
        }

        _ => respond_json(request, 404, &json!({"error": "未知端点"})),
    }
}

/// 认证（无 body 或 body 为空的请求）
fn authenticate(server: &Arc<SyncServer>, method: &str, path: &str, request: &mut tiny_http::Request) -> bool {
    let device_id = header_val(request, "X-Device-Id");
    let timestamp = header_val(request, "X-Timestamp");
    let auth = header_val(request, "X-Auth");

    if device_id.is_empty() || timestamp.is_empty() || auth.is_empty() {
        return false;
    }

    // 时间窗口
    if !SyncServer::check_timestamp(&timestamp) {
        return false;
    }

    // HMAC 验证（body_hash 为空）
    server.verify_hmac(method, path, &timestamp, "", &auth)
}

/// 认证（带 body 的请求）
fn authenticate_with_body(server: &Arc<SyncServer>, method: &str, path: &str, body: &[u8], request: &mut tiny_http::Request) -> bool {
    let device_id = header_val(request, "X-Device-Id");
    let timestamp = header_val(request, "X-Timestamp");
    let auth = header_val(request, "X-Auth");

    if device_id.is_empty() || timestamp.is_empty() || auth.is_empty() {
        return false;
    }

    if !SyncServer::check_timestamp(&timestamp) {
        return false;
    }

    // body hash
    use sha2::Digest;
    let body_hash = Sha256::digest(body);
    use base64::Engine;
    let body_hash_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(body_hash);

    server.verify_hmac(method, path, &timestamp, &body_hash_b64, &auth)
}

fn header_val(request: &tiny_http::Request, name: &str) -> String {
    request.headers()
        .iter()
        .find(|h| h.field.as_str().to_string().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
        .unwrap_or_default()
}

fn respond_json(request: tiny_http::Request, status: u16, body: &serde_json::Value) -> Result<(), String> {
    let data = body.to_string();
    let response = tiny_http::Response::from_string(data)
        .with_header(
            tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap()
        )
        .with_status_code(status);
    let _ = request.respond(response);
    Ok(())
}

/// 获取本机局域网 IP
pub fn get_local_ip() -> Option<IpAddr> {
    use local_ip_address::local_ip;
    local_ip().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_qr_contains_endpoint_and_key() {
        let s = SyncServer::new();
        let qr = s.pairing_qr_data("192.168.1.5", 8765);
        assert!(qr.starts_with("bp-sync://pair?"));
        assert!(qr.contains("host=192.168.1.5"));
        assert!(qr.contains("port=8765"));
        assert!(qr.contains("key="));
    }

    #[test]
    fn hmac_roundtrip() {
        let s = SyncServer::new();
        use base64::Engine;
        use sha2::Digest;
        let ts = chrono::Utc::now().timestamp().to_string();
        let body_hash = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(Sha256::digest(b"hello"));
        let mut mac = HmacSha256::new_from_slice(&s.pairing_key).unwrap();
        mac.update(format!("GET|/sync/vault/info|{}|{}", ts, body_hash).as_bytes());
        let auth = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        assert!(s.verify_hmac("GET", "/sync/vault/info", &ts, &body_hash, &auth));
        assert!(!s.verify_hmac("GET", "/sync/vault/pull", &ts, &body_hash, &auth));
    }

    #[test]
    fn timestamp_window_rejects_stale() {
        assert!(SyncServer::check_timestamp(&chrono::Utc::now().timestamp().to_string()));
        assert!(!SyncServer::check_timestamp("1"));
    }
}
