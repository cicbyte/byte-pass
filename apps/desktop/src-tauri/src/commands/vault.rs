//! Vault 相关的 Tauri 命令

use byte_pass_core::{commands, model, vault};
use serde::{Deserialize, Serialize};

/// 安全获取 vault 锁（mutex 中毒时返回错误而非 panic）
macro_rules! lock_vault {
    ($state:expr) => {
        match $state.vault.lock() {
            Ok(v) => v,
            Err(e) => return ApiResponse::err(format!("内部错误: {}", e)),
        }
    };
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.into()),
        }
    }
}

/// 将当前内存中的 vault 数据保存到磁盘
fn auto_save(state: &crate::state::AppState) {
    if let Ok(v) = state.vault.lock() {
        if !v.is_locked {
            if let Some(ref key) = v.master_key {
                let data = model::VaultData {
                    entries: v.entries.clone(),
                    categories: v.categories.clone(),
                    tags: v.tags.clone(),
                };
                if let Err(e) = vault::save_vault(&v.vault_name, &data, key) {
                    eprintln!("自动保存失败: {}", e);
                }
            }
        }
    }
}

// ==================== 保险库管理 ====================

/// 获取保险库列表
#[tauri::command]
pub fn list_vaults() -> ApiResponse<Vec<model::VaultEntry>> {
    let vaults = vault::list_vaults();
    ApiResponse::ok(vaults)
}

/// 创建新保险库
#[tauri::command]
pub fn create_vault(name: String, password: String, hint: Option<String>) -> ApiResponse<()> {
    match vault::create_vault(&name, &password, &hint.unwrap_or_default()) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 删除保险库
#[tauri::command]
pub fn delete_vault(name: String) -> ApiResponse<()> {
    match vault::delete_vault(&name) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 导入保险库文件
#[tauri::command]
pub fn import_vault(source_path: String, name: String) -> ApiResponse<()> {
    match vault::import_vault(&source_path, &name) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 解锁保险库
#[tauri::command]
pub fn unlock_vault(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
    password: String,
) -> ApiResponse<()> {
    match vault::unlock_vault(&name, &password) {
        Ok(result) => {
            if let Ok(mut v) = state.vault.lock() {
                v.vault_name = name;
                v.entries = result.data.entries;
                v.categories = result.data.categories;
                v.tags = result.data.tags;
                v.master_key = Some(result.master_key);
                v.is_locked = false;
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 锁定保险库
#[tauri::command]
pub fn lock_vault(state: tauri::State<'_, crate::state::AppState>) -> ApiResponse<()> {
    state.lock();
    ApiResponse::ok(())
}

/// 检查是否有保险库
#[tauri::command]
pub fn has_vaults() -> bool {
    vault::has_vaults()
}

/// 获取保险库提示信息
#[tauri::command]
pub fn get_hint(name: String) -> ApiResponse<String> {
    match vault::get_hint(&name) {
        Ok(hint) => ApiResponse::ok(hint),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取当前保险库名称
#[tauri::command]
pub fn get_vault_name(state: tauri::State<'_, crate::state::AppState>) -> ApiResponse<String> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(vault.vault_name.clone())
}

/// 修改保险库密码（同时更新内存中的 master_key）
#[tauri::command]
pub fn change_vault_password(
    state: tauri::State<'_, crate::state::AppState>,
    old_password: String,
    new_password: String,
) -> ApiResponse<()> {
    let vault_name = {
        let vault = lock_vault!(state);
        if vault.is_locked {
            return ApiResponse::err("vault 已锁定");
        }
        vault.vault_name.clone()
    };
    match vault::change_password(&vault_name, &old_password, &new_password) {
        Ok(new_key) => {
            // 更新内存中的 master_key（旧密钥 drop 时 Zeroizing 自动清零）
            if let Ok(mut v) = state.vault.lock() {
                v.master_key = Some(new_key);
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

// ==================== 条目管理 ====================

/// 获取条目列表
#[tauri::command]
pub fn get_entries(
    state: tauri::State<'_, crate::state::AppState>,
    search: Option<String>,
    category: Option<String>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    let query = model::SearchQuery {
        keyword: search.unwrap_or_default(),
        category,
        include_archived: false,
    };

    let entries = commands::search_entries(&vault.entries, &query);
    ApiResponse::ok(entries)
}

/// 获取单个条目
#[tauri::command]
pub fn get_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<model::Entry> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::get_entry_by_id(&vault.entries, &id) {
        Ok(entry) => ApiResponse::ok(entry.clone()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 创建新条目
#[tauri::command]
pub fn create_entry(
    state: tauri::State<'_, crate::state::AppState>,
    entry: model::EntryInput,
) -> ApiResponse<String> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::add_entry(&mut vault.entries, entry) {
            Ok(id) => {
                let id_clone = id.clone();
                drop(vault);
                auto_save(&state);
                ApiResponse::ok(id_clone)
            }
            Err(e) => ApiResponse::err(e.to_string()),
        },
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 更新条目
#[tauri::command]
pub fn update_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
    entry: model::EntryInput,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::update_entry(&mut vault.entries, &id, entry) {
            Ok(_) => {
                drop(vault);
                auto_save(&state);
                ApiResponse::ok(())
            }
            Err(e) => ApiResponse::err(e.to_string()),
        },
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 删除条目
#[tauri::command]
pub fn delete_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::delete_entry(&mut vault.entries, &id) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

// ==================== 工具 ====================

/// 复制到剪贴板
#[tauri::command]
pub async fn copy_to_clipboard(
    _app: tauri::AppHandle,
    text: String,
    clear_after: Option<u32>,
) -> ApiResponse<()> {
    match commands::copy_to_clipboard(&text) {
        Ok(_) => {
            if let Some(seconds) = clear_after {
                tokio::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_secs(seconds as u64)).await;
                    if let Err(e) = commands::copy_to_clipboard("") {
                        eprintln!("清空剪贴板失败: {}", e);
                    }
                });
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 生成随机密码
#[tauri::command]
pub fn generate_password(options: model::PasswordOptions) -> ApiResponse<String> {
    let password = commands::generate_password(&options);
    ApiResponse::ok(password)
}

/// 获取 TOTP 验证码
#[tauri::command]
pub fn get_totp(secret: String) -> ApiResponse<(String, u64)> {
    match commands::generate_totp(&secret) {
        Ok((code, remaining)) => ApiResponse::ok((code, remaining)),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 检查密码是否泄露 (HIBP)
#[tauri::command]
pub async fn check_password_leaked(password: String) -> ApiResponse<(bool, u32)> {
    match commands::check_password_leaked(&password).await {
        Ok(result) => ApiResponse::ok(result),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

// ==================== 配置 ====================

/// 获取配置
#[tauri::command]
pub fn get_config() -> ApiResponse<model::Config> {
    let config = vault::load_config();
    ApiResponse::ok(config)
}

/// 更新配置
#[tauri::command]
pub fn update_config(config: model::Config) -> ApiResponse<()> {
    match vault::save_config(&config) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

// ==================== 分类管理 ====================

/// 获取所有分类列表
#[tauri::command]
pub fn get_categories(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<String>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let cats = commands::get_all_categories(&vault.categories, &vault.entries);
    ApiResponse::ok(cats)
}

/// 新增分类
#[tauri::command]
pub fn create_category(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::add_category(&mut vault.categories, &name) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 重命名分类
#[tauri::command]
pub fn rename_category(
    state: tauri::State<'_, crate::state::AppState>,
    old_name: String,
    new_name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    // 使用解构借用避免 borrow checker 冲突
    let crate::state::VaultState { ref mut categories, ref mut entries, .. } = *vault;
    if let Err(e) = commands::rename_category(categories, entries, &old_name, &new_name) {
        return ApiResponse::err(e.to_string());
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

/// 删除分类
#[tauri::command]
pub fn delete_category(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let original_len = vault.categories.len();
    vault.categories.retain(|c| *c != name);
    if vault.categories.len() == original_len {
        return ApiResponse::err("分类不存在");
    }
    for entry in vault.entries.iter_mut() {
        if entry.category == name {
            entry.category = String::new();
        }
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

// ==================== 标签管理 ====================

/// 获取所有标签列表
#[tauri::command]
pub fn get_tags(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<String>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let tags = commands::get_all_tags(&vault.tags, &vault.entries);
    ApiResponse::ok(tags)
}

/// 新增标签
#[tauri::command]
pub fn create_tag(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::add_tag(&mut vault.tags, &name) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 重命名标签
#[tauri::command]
pub fn rename_tag(
    state: tauri::State<'_, crate::state::AppState>,
    old_name: String,
    new_name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    // 使用解构借用避免 borrow checker 冲突
    let crate::state::VaultState { ref mut tags, ref mut entries, .. } = *vault;
    if let Err(e) = commands::rename_tag(tags, entries, &old_name, &new_name) {
        return ApiResponse::err(e.to_string());
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

/// 删除标签
#[tauri::command]
pub fn delete_tag(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let original_len = vault.tags.len();
    vault.tags.retain(|t| *t != name);
    if vault.tags.len() == original_len {
        return ApiResponse::err("标签不存在");
    }
    for entry in vault.entries.iter_mut() {
        entry.tags.retain(|t| *t != name);
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

// ==================== 收藏 ====================

/// 切换条目收藏状态
#[tauri::command]
pub fn toggle_favorite(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<bool> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::toggle_favorite(&mut vault.entries, &id) {
        Ok(fav) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(fav)
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取收藏条目
#[tauri::command]
pub fn get_favorites(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let favs = commands::get_favorites(&vault.entries);
    ApiResponse::ok(favs)
}

// ==================== 归档 ====================

/// 切换条目归档状态
#[tauri::command]
pub fn toggle_archive(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<bool> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::toggle_archive(&mut vault.entries, &id) {
        Ok(archived) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(archived)
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取归档条目
#[tauri::command]
pub fn get_archived(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let archived = commands::get_archived(&vault.entries);
    ApiResponse::ok(archived)
}
