//! 回归测试：/sync/register 的 X-Pairing-Key 头应大小写不敏感
//! （Dart http 包在 Android 上会发小写 `x-pairing-key`）。

#[path = "../src/state.rs"]
mod state;
#[path = "../src/sync_server.rs"]
mod sync_server;

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[test]
fn server_accepts_lowercase_pairing_header() {
    let server = Arc::new(sync_server::SyncServer::new_with_name("test".into()));
    let state = Arc::new(state::AppState::new());
    let shutdown = Arc::new(AtomicBool::new(false));
    let (s2, st2, sh2) = (server.clone(), state.clone(), shutdown.clone());
    let port = 18765u16;
    let srv = std::thread::spawn(move || {
        let _ = sync_server::start_sync_server_with_shutdown(s2, st2, port, sh2);
    });
    std::thread::sleep(std::time::Duration::from_millis(300));

    let key = {
        use base64::Engine;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&server.pairing_key)
    };
    let body = r#"{"device_id":"t1","device_name":"Phone"}"#;
    let req = format!(
        "POST /sync/register HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nx-pairing-key: {key}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).unwrap();

    shutdown.store(true, Ordering::SeqCst);
    let _ = srv.join();

    assert!(resp.starts_with("HTTP/1.1 200"), "response: {resp}");
    assert!(resp.contains("\"ok\":true"), "response: {resp}");
}

#[test]
fn sync_server_rebinds_port_after_stop() {
    let port = 18766u16;
    let server = Arc::new(sync_server::SyncServer::new_with_name("test".into()));
    let state = Arc::new(state::AppState::new());
    let shutdown = Arc::new(AtomicBool::new(false));
    sync_server::start_sync_server_with_shutdown(server, state, port, shutdown.clone())
        .expect("first bind");
    shutdown.store(true, Ordering::SeqCst);
    std::thread::sleep(std::time::Duration::from_millis(500));

    let server = Arc::new(sync_server::SyncServer::new_with_name("test".into()));
    let state = Arc::new(state::AppState::new());
    sync_server::start_sync_server_with_shutdown(server, state, port, Arc::new(AtomicBool::new(false)))
        .expect("port should be released after stop");
}
