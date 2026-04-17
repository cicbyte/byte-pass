import { invoke } from "@tauri-apps/api/core";

// ===== 类型定义 =====

export interface Entry {
  id: string;
  title: string;
  username: string;
  password: string;
  url: string;
  note: string;
  totp_secret: string;
  category: string;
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
}

export interface PasswordOptions {
  length: number;
  use_lowercase: boolean;
  use_uppercase: boolean;
  use_digits: boolean;
  use_symbols: boolean;
  exclude_ambiguous: boolean;
}

export interface Config {
  auto_lock_minutes: number;
  clipboard_clear_seconds: number;
  theme: string;
  language: string;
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

export interface GeneratePasswordParams {
  length: number;
  options: PasswordOptions;
}

export interface GetTotpParams {
  secret: string;
}

// ===== API 函数 =====

/**
 * 创建新 vault
 */
export async function createVault(
  password: string,
  hint?: string
): Promise<{ success: boolean; error?: string }> {
  return invoke("create_vault", { password, hint });
}

/**
 * 解锁 vault
 */
export async function unlockVault(
  password: string
): Promise<{ success: boolean; error?: string }> {
  return invoke("unlock_vault", { password });
}

/**
 * 锁定 vault
 */
export async function lockVault(): Promise<{ success: boolean }> {
  return invoke("lock_vault");
}

/**
 * 获取条目列表
 */
export async function getEntries(
  search?: string,
  category?: string
): Promise<{ entries: Entry[] }> {
  return invoke("get_entries", { search, category });
}

/**
 * 获取单个条目
 */
export async function getEntry(id: string): Promise<{ entry: Entry }> {
  return invoke("get_entry", { id });
}

/**
 * 创建新条目
 */
export async function createEntry(
  entry: EntryInput
): Promise<{ success: boolean; id?: string; error?: string }> {
  return invoke("create_entry", { entry });
}

/**
 * 更新条目
 */
export async function updateEntry(
  id: string,
  entry: EntryInput
): Promise<{ success: boolean; error?: string }> {
  return invoke("update_entry", { id, entry });
}

/**
 * 删除条目
 */
export async function deleteEntry(
  id: string
): Promise<{ success: boolean; error?: string }> {
  return invoke("delete_entry", { id });
}

/**
 * 复制到剪贴板
 */
export async function copyToClipboard(
  text: string,
  clearAfter?: number
): Promise<{ success: boolean }> {
  return invoke("copy_to_clipboard", { text, clear_after: clearAfter });
}

/**
 * 生成随机密码
 */
export async function generatePassword(
  length: number,
  options: PasswordOptions
): Promise<{ password: string }> {
  return invoke("generate_password", { length, options });
}

/**
 * 获取 TOTP 验证码
 */
export async function getTotp(
  secret: string
): Promise<{ code: string; remaining: number }> {
  return invoke("get_totp", { secret });
}

/**
 * 获取配置
 */
export async function getConfig(): Promise<{ config: Config }> {
  return invoke("get_config");
}

/**
 * 更新配置
 */
export async function updateConfig(
  config: Config
): Promise<{ success: boolean }> {
  return invoke("update_config", { config });
}

/**
 * 检查密码是否泄露
 */
export async function checkPasswordLeaked(
  password: string
): Promise<{ leaked: boolean; count?: number }> {
  return invoke("check_password_leaked", { password });
}

/**
 * 检查 vault 是否存在
 */
export async function vaultExists(): Promise<boolean> {
  return invoke("vault_exists");
}

/**
 * 获取 vault 提示信息
 */
export async function getHint(): Promise<string> {
  return invoke("get_hint");
}
