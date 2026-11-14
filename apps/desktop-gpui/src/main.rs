#![cfg_attr(windows, windows_subsystem = "windows")]
//! byte-pass 原生桌面端（GPUI）入口。
//!
//! 架构：GPUI Kit 应用壳 + byte-pass-core 直调（无 IPC）。
//! 窗口与原版 Tauri 配置一致：1280×800、最小 900×600、无系统装饰（导航栏即标题栏）。
//!

mod assets;
mod activity;
mod biometric;
mod clipboard;
mod docs_server;
mod events;
mod firewall;
mod motion;
mod prefs;
mod quick;
mod route;
mod screens;
mod shell;
mod state;
mod style;
mod sync_server;
mod system_events;
mod theme;
mod theme_colors;
mod wallpaper;
mod wallpaper_files;
mod webview;
mod widgets;
mod win32;

use std::sync::Arc;

use gpui_kit::component::Root;
use gpui_kit::*;

use crate::state::AppState;

fn main() {
    application()
        .with_assets(assets::AppAssets)
        .run(|cx| {
            init(cx);
            gpui_kit::component::set_locale("zh-CN");

            // 单实例：已有实例在跑就把它唤到前台，自己退出。要在开数据目录之前做；
            // 不做任何环境变量豁免，否则测试/调试入口可能绕开互斥体造成多实例并存。
            if !win32::single_instance() {
                cx.quit();
                return;
            }

            // 与 Tauri 版/CLI 共用同一份数据目录（~/.cicbyte/apps/byte-pass）
            let state = Arc::new(AppState::new());
            let prefs_dir = byte_pass_core::vault::config_dir();
            let prefs_path = prefs::Prefs::path_in(Some(&prefs_dir));
            let prefs = prefs::Prefs::load(prefs_path.as_deref());

            // 壁纸（文件在数据目录、设置在偏好里）与动画偏好：都要赶在首次取调色板之前建好
            let data_dir = byte_pass_core::vault::data_dir();
            wallpaper::init(prefs.wallpaper.clone(), Some(data_dir.as_path()), cx);
            motion::init(prefs.motion.clone(), cx);
            // 主题：跟随上次选的预设 + 明暗（默认纸墨暗色）
            theme::apply(cx, &theme::palette_for(&prefs));

            // 文档是可选功能：默认不带——不显示入口、不起服务、不建 WebView2。
            // 用户在「设置 → 偏好」开启后才预热静态服务与内嵌浏览器
            let docs_base = prefs.docs_enabled.then(docs_server::ensure_running).flatten();

            // 系统锁屏 / 睡眠联动锁定（Windows）
            system_events::spawn_system_lock_watcher(state.clone());

            open_window(window_options(&prefs, cx), cx, move |window, cx| {
                window.set_window_title("byte-pass");
                // 托盘 / 全局快捷键 / 快速窗口（依赖主窗口句柄）
                quick::init(state.clone(), win32::hwnd_of(window), cx);
                // 文档内嵌浏览器预热（仅开启了内置文档）：后台创建 + 加载好，进文档页即显
                if let Some(base) = &docs_base {
                    webview::prewarm(win32::hwnd_of(window), base);
                }
                cx.new(|cx| {
                    let app = cx.new(|cx| shell::App::new(state, prefs, prefs_path, window, cx));
                    // Root 挂在最外层：承载弹窗 / 通知 / 浮层等呈现层
                    Root::new(app, window, cx)
                })
            })
            .detach_and_log_err(cx);
        });
}

fn window_options(prefs: &prefs::Prefs, cx: &App) -> WindowOptions {
    let bounds = prefs
        .window
        .map(|r| Bounds {
            origin: point(px(r.x as f32), px(r.y as f32)),
            size: size(px(r.w as f32), px(r.h as f32)),
        })
        .unwrap_or_else(|| Bounds::centered(None, size(px(1280.), px(800.)), cx));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(900.), px(600.))),
        // 隐藏系统标题栏：导航栏自绘并承担拖动 / 窗口控制
        titlebar: Some(TitlebarOptions {
            title: Some("byte-pass".into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    }
}
