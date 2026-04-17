import { invoke } from "@tauri-apps/api/core";

export const preferencesApi = {
  /** 本地数据目录（ByteLog Desktop 本地缓存/壁纸根） */
  dataDir: () => invoke<string>("data_dir"),

  /** 用系统默认浏览器打开 URL */
  openUrl: (url: string) => invoke<void>("open_url", { url }),
};
