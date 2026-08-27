import { invoke } from "@tauri-apps/api/core";

export const systemApi = {
  /** 启动时全局快捷键注册警告（取后清空，仅在注册失败时有内容） */
  shortcutWarnings: () => invoke<string[]>("get_shortcut_warnings"),
};
