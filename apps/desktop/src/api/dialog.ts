import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

export const dialogApi = {
  ping: () => invoke<string>("ping"),

  /** 在系统文件管理器中打开指定路径（目录则打开，文件则定位选中） */
  openInFolder: (path: string) => invoke<void>("open_in_folder", { path }),

  /** 让用户选一个目录（dialog 插件），返回绝对路径或 null */
  pickDirectory: async (): Promise<string | null> => {
    const selected = await open({ directory: true, multiple: false });
    if (Array.isArray(selected)) return selected[0] ?? null;
    return selected ?? null;
  },

  /** 让用户选单个文件，返回绝对路径或 null */
  pickFile: async (): Promise<string | null> => {
    const selected = await open({ directory: false, multiple: false });
    if (Array.isArray(selected)) return selected[0] ?? null;
    return selected ?? null;
  },

  /** 选择导出文件保存路径 */
  pickExportPath: async (format: "json" | "csv"): Promise<string | null> => {
    const d = new Date();
    const stamp = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    const ext = format === "json" ? "json" : "csv";
    const label = format === "json" ? "JSON" : "CSV";
    const path = await save({
      defaultPath: `byte-pass-export-${stamp}.${ext}`,
      filters: [{ name: `${label} 文件`, extensions: [ext] }],
    });
    if (!path) return null;
    return path.endsWith(`.${ext}`) ? path : `${path}.${ext}`;
  },

  /** 选择要导入的文件 */
  pickImportFile: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      filters: [
        { name: "支持的格式", extensions: ["json", "csv"] },
        { name: "JSON", extensions: ["json"] },
        { name: "CSV", extensions: ["csv"] },
      ],
    });
    if (Array.isArray(selected)) return selected[0] ?? null;
    return selected ?? null;
  },

  /** 保存对话框：让用户选择导出路径（默认带日期戳的 zip 文件名），返回绝对路径或 null（取消） */
  pickSavePath: async (): Promise<string | null> => {
    const d = new Date();
    const stamp = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    const path = await save({
      defaultPath: `byte-pass-backup-${stamp}.zip`,
      filters: [{ name: "ZIP 备份", extensions: ["zip"] }],
    });
    if (!path) return null;
    return path.endsWith(".zip") ? path : `${path}.zip`;
  },
};
