import { invoke } from "@tauri-apps/api/core";

// ===== 类型定义 =====

/** Rust 端 ApiResponse<T> 的 JSON 结构 */
interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

export interface Entry {
  id: string;
  title: string;
  username: string;
  password: string;
  url: string;
  note: string;
  totp_secret: string;
  category: string;
  tags: string[];
  favorite: boolean;
  archived: boolean;
  /** 回收站标记（旧数据可能缺省） */
  deleted?: boolean;
  deleted_at?: number | null;
  created_at: number;
  updated_at: number;
}

export interface EntryInput {
  title: string;
  username: string;
  password: string;
  url: string;
  note: string;
  totp_secret: string;
  category: string;
  tags: string[];
}

export interface PasswordOptions {
  length: number;
  use_lowercase: boolean;
  use_uppercase: boolean;
  use_digits: boolean;
  use_symbols: boolean;
  exclude_ambiguous: boolean;
}

export interface Shortcuts {
  quick_search: string;
  quick_add: string;
  lock: string;
  toggle_window: string;
}

export interface Config {
  auto_lock_minutes: number;
  clipboard_clear_seconds: number;
  theme: string;
  language: string;
  hide_to_tray: boolean;
  shortcuts: Shortcuts;
}

export interface CreateVaultParams {
  password: string;
  hint?: string;
}

export interface UnlockVaultParams {
  password: string;
}

export interface GetEntriesParams {
  search?: string;
  category?: string;
}

export interface CreateEntryParams {
  entry: EntryInput;
}

export interface UpdateEntryParams {
  id: string;
  entry: EntryInput;
}

export interface DeleteEntryParams {
  id: string;
}

export interface CopyToClipboardParams {
  text: string;
  clear_after?: number;
}

export interface VaultEntry {
  name: string;
  file: string;
  hint: string;
  created_at: number;
}

export interface GeneratePasswordParams {
  length: number;
  options: PasswordOptions;
}

export interface GetTotpParams {
  secret: string;
}

// ===== API 函数 =====

/**
 * 获取保险库列表
 */
export async function listVaults(): Promise<VaultEntry[]> {
  const res: ApiResponse<VaultEntry[]> = await invoke("list_vaults");
  return res.data ?? [];
}

/**
 * 创建新保险库
 */
export async function createVault(
  name: string,
  password: string,
  hint?: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("create_vault", { name, password, hint });
  return { success: res.success, error: res.error };
}

/**
 * 删除保险库
 */
export async function deleteVault(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("delete_vault", { name });
  return { success: res.success, error: res.error };
}

/**
 * 导入保险库文件
 */
export async function importVault(
  sourcePath: string,
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("import_vault", { source_path: sourcePath, name });
  return { success: res.success, error: res.error };
}

/**
 * 解锁保险库
 */
export async function unlockVault(
  name: string,
  password: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("unlock_vault", { name, password });
  return { success: res.success, error: res.error };
}

/**
 * 锁定 vault
 */
export async function lockVault(): Promise<{ success: boolean }> {
  const res: ApiResponse<null> = await invoke("lock_vault_cmd");
  return { success: res.success };
}

/**
 * 检查是否有保险库
 */
export async function hasVaults(): Promise<boolean> {
  return invoke("has_vaults");
}

/**
 * 获取当前保险库名称
 */
export async function getVaultName(): Promise<string> {
  const res: ApiResponse<string> = await invoke("get_vault_name");
  return res.data ?? "";
}

/**
 * 修改保险库密码
 */
export async function changeVaultPassword(
  oldPassword: string,
  newPassword: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("change_vault_password", { old_password: oldPassword, new_password: newPassword });
  return { success: res.success, error: res.error };
}

// ===== Windows Hello 快速解锁 =====

export interface BiometricStatus {
  /** Windows Hello（指纹/人脸/PIN）是否可用 */
  available: boolean;
  /** 是否已启用快速解锁 */
  enabled: boolean;
}

/**
 * 查询快速解锁状态
 */
export async function biometricStatus(name: string): Promise<BiometricStatus> {
  const res: ApiResponse<BiometricStatus> = await invoke("biometric_status", { name });
  return res.data ?? { available: false, enabled: false };
}

/**
 * 启用快速解锁（封存当前会话主密钥，要求已解锁）
 */
export async function biometricEnable(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("biometric_enable", { name });
  return { success: res.success, error: res.error };
}

/**
 * 关闭快速解锁（删除封存）
 */
export async function biometricDisable(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("biometric_disable", { name });
  return { success: res.success, error: res.error };
}

/**
 * Windows Hello 快速解锁（指纹/人脸/PIN 验证）
 */
export async function biometricUnlock(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("biometric_unlock", { name });
  return { success: res.success, error: res.error };
}

/**
 * 获取条目列表
 */
export async function getEntries(
  search?: string,
  category?: string
): Promise<{ entries: Entry[] }> {
  const res: ApiResponse<Entry[]> = await invoke("get_entries", { search, category });
  return { entries: res.data ?? [] };
}

/**
 * 获取单个条目
 */
export async function getEntry(id: string): Promise<{ entry: Entry | null }> {
  const res: ApiResponse<Entry> = await invoke("get_entry", { id });
  return { entry: res.data ?? null };
}

/**
 * 创建新条目
 */
export async function createEntry(
  entry: EntryInput
): Promise<{ success: boolean; id?: string; error?: string }> {
  const res: ApiResponse<string> = await invoke("create_entry", { entry });
  return { success: res.success, id: res.data, error: res.error };
}

/**
 * 更新条目
 */
export async function updateEntry(
  id: string,
  entry: EntryInput
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("update_entry", { id, entry });
  return { success: res.success, error: res.error };
}

/**
 * 删除条目
 */
export async function deleteEntry(
  id: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("delete_entry", { id });
  return { success: res.success, error: res.error };
}

/**
 * 复制到剪贴板
 */
export async function copyToClipboard(
  text: string,
  clearAfter?: number
): Promise<{ success: boolean }> {
  const res: ApiResponse<null> = await invoke("copy_to_clipboard", { text, clear_after: clearAfter });
  return { success: res.success };
}

/**
 * 生成随机密码
 */
export async function generatePassword(
  options: PasswordOptions
): Promise<{ password: string }> {
  const res: ApiResponse<string> = await invoke("generate_password", { options });
  return { password: res.data ?? "" };
}

export async function generatePassphrase(
  wordCount: number,
  separator: string
): Promise<{ password: string }> {
  const res: ApiResponse<string> = await invoke("generate_passphrase", { word_count: wordCount, separator });
  return { password: res.data ?? "" };
}

/**
 * 获取 TOTP 验证码
 */
export async function getTotp(
  secret: string
): Promise<{ code: string; remaining: number }> {
  const res: ApiResponse<[string, number]> = await invoke("get_totp", { secret });
  if (res.data) {
    return { code: res.data[0], remaining: res.data[1] };
  }
  return { code: "", remaining: 0 };
}

/**
 * 获取配置
 */
export async function getConfig(): Promise<{ config: Config }> {
  const defaultShortcuts: Shortcuts = {
    quick_search: "Ctrl+Alt+Space",
    quick_add: "Ctrl+Alt+N",
    lock: "Ctrl+Alt+L",
    toggle_window: "Ctrl+Alt+M",
  };
  const res: ApiResponse<Config> = await invoke("get_config");
  return { config: res.data ?? { auto_lock_minutes: 5, clipboard_clear_seconds: 20, theme: "dark", language: "zh", hide_to_tray: true, shortcuts: defaultShortcuts } };
}

/**
 * 更新配置
 */
export async function updateConfig(
  config: Config
): Promise<{ success: boolean }> {
  const res: ApiResponse<null> = await invoke("update_config", { config });
  return { success: res.success };
}

/**
 * 检查密码是否泄露
 */
export async function checkPasswordLeaked(
  password: string
): Promise<{ leaked: boolean; count: number }> {
  const res: ApiResponse<[boolean, number]> = await invoke("check_password_leaked", { password });
  if (res.data) {
    return { leaked: res.data[0], count: res.data[1] };
  }
  return { leaked: false, count: 0 };
}

/**
 * 获取 vault 提示信息
 */
export async function getHint(name: string): Promise<string> {
  const res: ApiResponse<string> = await invoke("get_hint", { name });
  return res.data ?? "";
}

/**
 * 获取所有分类列表
 */
export async function getCategories(): Promise<string[]> {
  const res: ApiResponse<string[]> = await invoke("get_categories");
  return res.data ?? [];
}

/**
 * 新增分类
 */
export async function createCategory(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("create_category", { name });
  return { success: res.success, error: res.error };
}

/**
 * 重命名分类
 */
export async function renameCategory(
  oldName: string,
  newName: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("rename_category", { old_name: oldName, new_name: newName });
  return { success: res.success, error: res.error };
}

/**
 * 删除分类
 */
export async function deleteCategory(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("delete_category", { name });
  return { success: res.success, error: res.error };
}

/**
 * 获取所有标签列表
 */
export async function getTags(): Promise<string[]> {
  const res: ApiResponse<string[]> = await invoke("get_tags");
  return res.data ?? [];
}

/**
 * 新增标签
 */
export async function createTag(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("create_tag", { name });
  return { success: res.success, error: res.error };
}

/**
 * 重命名标签
 */
export async function renameTag(
  oldName: string,
  newName: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("rename_tag", { old_name: oldName, new_name: newName });
  return { success: res.success, error: res.error };
}

/**
 * 删除标签
 */
export async function deleteTag(
  name: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("delete_tag", { name });
  return { success: res.success, error: res.error };
}

/**
 * 切换条目收藏状态
 */
export async function toggleFavorite(
  id: string
): Promise<{ success: boolean; favorite?: boolean; error?: string }> {
  const res: ApiResponse<boolean> = await invoke("toggle_favorite", { id });
  return { success: res.success, favorite: res.data, error: res.error };
}

/**
 * 获取收藏条目列表
 */
export async function getFavorites(): Promise<{ entries: Entry[] }> {
  const res: ApiResponse<Entry[]> = await invoke("get_favorites");
  return { entries: res.data ?? [] };
}

/**
 * 切换条目归档状态
 */
export async function toggleArchive(  id: string
): Promise<{ success: boolean; archived?: boolean; error?: string }> {
  const res: ApiResponse<boolean> = await invoke("toggle_archive", { id });
  return { success: res.success, archived: res.data, error: res.error };
}

/**
 * 获取归档条目列表
 */
export async function getArchived(): Promise<{ entries: Entry[] }> {
  const res: ApiResponse<Entry[]> = await invoke("get_archived");
  return { entries: res.data ?? [] };
}

// ==================== 数据导入导出 ====================

/** 导出条目到文件 */
export async function exportEntries(
  format: "json" | "csv",
  path: string
): Promise<{ success: boolean; count?: number; error?: string }> {
  const res: ApiResponse<number> = await invoke("export_entries", { format, path });
  return { success: res.success, count: res.data, error: res.error };
}

/** 预览导入文件 */
export interface ImportPreviewItem {
  title: string;
  username: string;
  status: "Imported" | "Skipped";
}

export async function previewImport(
  path: string,
  password?: string
): Promise<{ success: boolean; items?: ImportPreviewItem[]; error?: string }> {
  const res: ApiResponse<ImportPreviewItem[]> = await invoke("preview_import", { path, password });
  return { success: res.success, items: res.data, error: res.error };
}

/** 执行导入（加密导出文件需提供导出密码） */
export async function importEntries(
  path: string,
  password?: string
): Promise<{ success: boolean; count?: number; error?: string }> {
  const res: ApiResponse<number> = await invoke("import_entries", { path, password });
  return { success: res.success, count: res.data, error: res.error };
}

// ===== 回收站 =====

/**
 * 回收站列表（按删除时间倒序）
 */
export async function getTrash(): Promise<Entry[]> {
  const res: ApiResponse<Entry[]> = await invoke("get_trash");
  return res.data ?? [];
}

/**
 * 从回收站恢复条目
 */
export async function restoreEntry(
  id: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("restore_entry", { id });
  return { success: res.success, error: res.error };
}

/**
 * 彻底删除条目（不可恢复）
 */
export async function purgeEntry(
  id: string
): Promise<{ success: boolean; error?: string }> {
  const res: ApiResponse<null> = await invoke("purge_entry", { id });
  return { success: res.success, error: res.error };
}

/**
 * 清空回收站（返回清除数量）
 */
export async function emptyTrash(): Promise<{ count: number; success: boolean; error?: string }> {
  const res: ApiResponse<number> = await invoke("empty_trash");
  return { count: res.data ?? 0, success: res.success, error: res.error };
}

// ===== 密码健康审计 =====

export interface AuditItem {
  id: string;
  title: string;
  username: string;
  detail: string;
}

export interface ReuseGroup {
  entries: AuditItem[];
  usage: number;
}

export interface AuditReport {
  total: number;
  score: number;
  weak: AuditItem[];
  reused: ReuseGroup[];
}

/**
 * 本地审计报告（弱密码/重复使用/健康分），瞬时返回
 */
export async function getAuditReport(): Promise<AuditReport | null> {
  const res: ApiResponse<AuditReport> = await invoke("get_audit_report");
  return res.success ? res.data ?? null : null;
}

/**
 * HIBP 批量泄露检查（进度监听 audit:progress 事件）
 */
export async function checkLeaks(): Promise<{ leaked?: AuditItem[]; error?: string }> {
  const res: ApiResponse<AuditItem[]> = await invoke("check_leaks");
  return { leaked: res.data, error: res.error };
}

// ===== 局域网同步 =====

export interface SyncStatus {
  running: boolean;
  port: number;
  local_ip: string | null;
  vault_name: string;
  paired_devices: { device_id: string; device_name: string; paired_at: number }[];
}

export interface PairingQR {
  qr_data: string;
  host: string;
  port: number;
  code: string;
}

export async function startSync(port?: number): Promise<SyncStatus | null> {
  const res: ApiResponse<SyncStatus> = await invoke("start_sync", { port });
  return res.success ? res.data ?? null : null;
}

export async function stopSync(): Promise<boolean> {
  const res: ApiResponse<null> = await invoke("stop_sync");
  return res.success;
}

export async function getSyncStatus(): Promise<SyncStatus | null> {
  const res: ApiResponse<SyncStatus> = await invoke("get_sync_status");
  return res.success ? res.data ?? null : null;
}

export async function getPairingQR(): Promise<PairingQR | null> {
  const res: ApiResponse<PairingQR> = await invoke("get_pairing_qr");
  return res.success ? res.data ?? null : null;
}
