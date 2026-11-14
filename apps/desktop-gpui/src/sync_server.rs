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
//! - GET  /sync/vaults         认证后列出桌面端全部保险库
//! - GET  /sync/vault/info     认证后返回 revision/hash/size（?vault= 指定库）
//! - GET  /sync/vault/pull     认证后返回加密 vault 字节流（?vault= 指定库）
//! - PUT  /sync/vault/push     认证后接收加密 vault（revision 防回滚，?vault= 指定库）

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
    /// 同步服务名称（同一桌面端跨重启稳定，用于移动端识别同一保险库）
    pub name: String,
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
        Self::new_with_name(String::new())
    }

    pub fn new_with_name(name: String) -> Self {
        use rand::RngCore;
        let mut key = vec![0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut key);
        Self {
            name,
            pairing_key: key,
            device_id: uuid::Uuid::new_v4().to_string(),
            running: AtomicBool::new(false),
            port: AtomicU64::new(0),
            paired_devices: std::sync::Mutex::new(Vec::new()),
            shutdown: AtomicBool::new(false),
        }
    }

    /// 生成 QR 码内容（配对 URI）；带稳定名称，IP / 配对密钥变化后仍可识别同一服务器
    pub fn pairing_qr_data(&self, host: &str, port: u16) -> String {
        use base64::Engine;
        let key_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&self.pairing_key);
        if self.name.is_empty() {
            format!(
                "bp-sync://pair?host={}&port={}&key={}&device={}",
                host, port, key_b64, self.device_id
            )
        } else {
            format!(
                "bp-sync://pair?host={}&port={}&key={}&device={}&name={}",
                host, port, key_b64, self.device_id, percent_encode(&self.name)
            )
        }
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

    // 绑定后立即返回，服务循环放后台线程并按 shutdown 轮询退出；
    // 这样端口占用能同步报给界面，停止后监听套接字也会随线程结束释放。
    std::thread::spawn(move || {
        loop {
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            match listener.recv_timeout(std::time::Duration::from_millis(200)) {
                Ok(Some(request)) => {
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
                Ok(None) => continue,
                Err(_) => break,
            }
        }
        server.running.store(false, Ordering::SeqCst);
        eprintln!("[byte-pass] 同步服务器已停止");
    });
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
                "server_name": server.name,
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

            // 验证配对密钥（头名大小写不敏感：Dart http 包在 Android 上会发小写）
            let pairing_key = header_ci(request.headers(), "X-Pairing-Key");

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

        ("GET", "/sync/vaults") => {
            if !authenticate(server, method, full_url, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let active = match app.vault.lock() {
                Ok(v) => {
                    if v.is_locked {
                        return respond_json(request, 423, &json!({"error": "保险库已锁定，请先在桌面端解锁"}));
                    }
                    v.vault_name.clone()
                }
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };

            let vaults: Vec<serde_json::Value> = vault::list_vaults()
                .into_iter()
                .map(|v| json!({"name": v.name, "hint": v.hint, "created_at": v.created_at}))
                .collect();
            respond_json(request, 200, &json!({"vaults": vaults, "active": active}))
        }

        ("GET", "/sync/vault/info") => {
            if !authenticate(server, method, full_url, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let active = match app.vault.lock() {
                Ok(v) => {
                    if v.is_locked {
                        return respond_json(request, 423, &json!({"error": "保险库已锁定，请先在桌面端解锁"}));
                    }
                    v.vault_name.clone()
                }
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };
            let vault_name = query_param(full_url, "vault")
                .filter(|s| !s.is_empty())
                .unwrap_or(active);

            let entry = match vault::list_vaults()
                .into_iter()
                .find(|v| v.name == vault_name)
            {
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

        ("GET", "/sync/vault/pull") => {
            if !authenticate(server, method, full_url, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let active = match app.vault.lock() {
                Ok(v) => {
                    if v.is_locked {
                        return respond_json(request, 423, &json!({"error": "保险库已锁定"}));
                    }
                    v.vault_name.clone()
                }
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };
            let vault_name = query_param(full_url, "vault")
                .filter(|s| !s.is_empty())
                .unwrap_or(active);

            let entry = match vault::list_vaults()
                .into_iter()
                .find(|v| v.name == vault_name)
            {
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

            if !authenticate_with_body(server, method, full_url, &body, &mut request) {
                return respond_json(request, 401, &json!({"error": "认证失败"}));
            }

            let state = app;
            let active = match app.vault.lock() {
                Ok(v) => {
                    if v.is_locked {
                        return respond_json(request, 423, &json!({"error": "保险库已锁定"}));
                    }
                    v.vault_name.clone()
                }
                Err(_) => return respond_json(request, 500, &json!({"error": "状态错误"})),
            };
            let vault_name = query_param(full_url, "vault")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| active.clone());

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

                    if vault_name != active {
                        // 推送的是非桌面端当前打开的库：只落盘，不替换内存里的当前库
                        eprintln!(
                            "[byte-pass] 同步推送成功（非当前库 {}）: revision {}",
                            vault_name, uploaded.header.revision
                        );
                        return respond_json(request, 200, &json!({
                            "ok": true,
                            "revision": uploaded.header.revision,
                        }));
                    }

                    // 重新加载到内存
                    let (data, key, has_common_fields) = {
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
                                            .unwrap_or(byte_pass_core::model::VaultData { entries: Vec::new(), categories: Vec::new(), tags: Vec::new(), common_fields: Vec::new() });
                                        // 旧版移动端不认识 common_fields，推送里没有该键：保留内存里的常用资料，
                                        // 避免旧客户端一次同步把新功能数据清空；新客户端会显式带上该键（含空数组）。
                                        let has_common_fields = serde_json::from_slice::<serde_json::Value>(&plain)
                                            .ok()
                                            .is_some_and(|v| v.get("common_fields").is_some());
                                        let k = mk.to_vec();
                                        (vd, k, has_common_fields)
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
                        if has_common_fields {
                            vs.common_fields = data.common_fields;
                        }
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

/// 解析 URL 查询参数（支持百分号编码与 `+` 空格）
fn query_param(url: &str, key: &str) -> Option<String> {
    let (_, query) = url.split_once('?')?;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(s: &str) -> String {
    fn hex(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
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

/// 精简 URL 百分号编码（非保留字符原样保留，其余按 UTF-8 字节编码）
fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{:02X}", c));
        }
    }
    out
}

/// 本机可用的 IPv4 网卡列表：`(ip, 展示名)`，展示名形如「WLAN · 192.168.31.92」
pub fn list_lan_interfaces() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if let Ok(ifas) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in ifas {
            if let IpAddr::V4(v4) = ip {
                if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() {
                    let ip_s = ip.to_string();
                    let label = if name.is_empty() {
                        ip_s.clone()
                    } else {
                        format!("{name} · {ip_s}")
                    };
                    out.push((ip_s, label));
                }
            }
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

/// 解析同步展示/配对用的主机 IP：优先用户选择的网卡，不存在则回退自动选择
pub fn resolve_host_ip(preferred: Option<&str>) -> String {
    if let Some(sel) = preferred.map(str::trim).filter(|s| !s.is_empty()) {
        if sel.parse::<std::net::Ipv4Addr>().is_ok() {
            return sel.to_string();
        }
    }
    get_local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "127.0.0.1".into())
}


/// 大小写不敏感地查找请求头（HTTP 头名本身不区分大小写；
/// Dart http 包在 Android 上会发出小写的 x-pairing-key）
fn header_ci(headers: &[tiny_http::Header], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}

/// 获取本机局域网 IP
///
/// 多网卡（VPN / WSL / Docker / 虚拟适配器）时不能依赖默认路由（可能指向 VPN 172.x），
/// 枚举全部 IPv4 并按家用局域网优先级挑一个：192.168.x.x > 10.x.x.x > 其它私网 > 任意非回环。
pub fn get_local_ip() -> Option<IpAddr> {
    let mut candidates: Vec<IpAddr> = Vec::new();
    if let Ok(ifas) = local_ip_address::list_afinet_netifas() {
        for (_, ip) in ifas {
            if let IpAddr::V4(v4) = ip {
                if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() {
                    candidates.push(ip);
                }
            }
        }
    }
    if candidates.is_empty() {
        if let Ok(ip) = local_ip_address::local_ip() {
            candidates.push(ip);
        }
    }
    candidates.into_iter().max_by_key(|ip| match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            if o[0] == 192 && o[1] == 168 {
                4
            } else if o[0] == 10 {
                3
            } else if o[0] == 172 && (16..=31).contains(&o[1]) {
                2 // 常见 VPN / WSL / Docker 网段，优先级最低
            } else {
                1
            }
        }
        IpAddr::V6(_) => 0,
    })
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
        assert!(!qr.contains("&name="), "空名称不带 name 参数");
    }

    #[test]
    fn pairing_qr_carries_percent_encoded_server_name() {
        let s = SyncServer::new_with_name("个人保险库".into());
        let qr = s.pairing_qr_data("192.168.1.5", 8765);
        assert!(qr.contains("&name=%E4%B8%AA%E4%BA%BA%E4%BF%9D%E9%99%A9%E5%BA%93"), "{qr}");
        assert_eq!(percent_encode("CICBYTE-PC"), "CICBYTE-PC");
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
    fn header_lookup_is_case_insensitive() {
        let lower = tiny_http::Header::from_bytes(&b"x-pairing-key"[..], &b"abc"[..]).unwrap();
        let upper = tiny_http::Header::from_bytes(&b"X-Pairing-Key"[..], &b"def"[..]).unwrap();
        assert_eq!(header_ci(std::slice::from_ref(&lower), "X-Pairing-Key").as_deref(), Some("abc"));
        assert_eq!(header_ci(std::slice::from_ref(&upper), "X-Pairing-Key").as_deref(), Some("def"));
        assert_eq!(header_ci(&[], "X-Pairing-Key"), None);
    }


    #[test]
    fn query_param_decodes_vault_names() {
        assert_eq!(
            query_param("/sync/vault/info?vault=uittest", "vault").as_deref(),
            Some("uittest")
        );
        assert_eq!(
            query_param("/sync/vault/info?vault=%E4%B8%AA%E4%BA%BA+%E5%BA%93", "vault").as_deref(),
            Some("个人 库")
        );
        assert_eq!(query_param("/sync/vault/info", "vault"), None);
        assert_eq!(query_param("/sync/vault/info?x=1&vault=work", "vault").as_deref(), Some("work"));
    }

    #[test]
    fn timestamp_window_rejects_stale() {
        assert!(SyncServer::check_timestamp(&chrono::Utc::now().timestamp().to_string()));
        assert!(!SyncServer::check_timestamp("1"));
    }
}
