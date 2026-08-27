/**
 * 桌面端 API 封装：通过 Tauri invoke 调用 Rust 端 command（src-tauri/src/lib.rs）
 *
 * 每个 Rust #[tauri::command] 在此对应一个类型安全的包装。
 *
 * 实现按域拆分到 ./<domain>.ts，本文件仅做聚合：将各域子对象展开合并为单一 `api`。
 */
import { dialogApi } from "./dialog";
import { wallpaperApi } from "./wallpaper";
import { preferencesApi } from "./preferences";
import { systemApi } from "./system";

export const api = {
  ...dialogApi,
  ...wallpaperApi,
  ...preferencesApi,
  ...systemApi,
};
