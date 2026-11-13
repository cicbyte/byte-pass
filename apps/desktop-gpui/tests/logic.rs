//! 纯逻辑单测。界面所在的 bin 不参与 `cargo test`（见 Cargo.toml 的 `test = false`：
//! gpui 视图代码的 test 构建会让 rustc 栈溢出），所以把不依赖界面的模块按路径引进来测。

#[path = "../src/state.rs"]
mod state;
#[path = "../src/sync_server.rs"]
mod sync_server;

#[path = "../src/docs_server.rs"]
mod docs_server;

#[path = "../src/win32.rs"]
mod win32;

#[path = "../src/firewall.rs"]
mod firewall;

