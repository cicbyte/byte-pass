//! Vault 文件管理：多保险库支持、创建、加载、保存、解锁、锁定

use fd_lock::RwLock;
use rand::rngs::OsRng;
use rand::RngCore;
use serde_json;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use crate::crypto;
use crate::error::{Error, Result};
use crate::model::*;

/// Vault 文件版本
const VAULT_VERSION: u8 = 1;

/// 获取数据根目录 ~/.cicbyte/apps/byte-pass
pub fn data_dir() -> PathBuf {
    dirs::home_dir()
        .expect("无法获取用户主目录，请检查系统配置")
        .join(".cicbyte")
        .join("apps")
        .join("byte-pass")
}

/// 获取保险库存储目录 ~/.cicbyte/apps/byte-pass/vaults
pub fn vaults_dir() -> PathBuf {
    data_dir().join("vaults")
}

/// 获取 vault 注册表路径
fn registry_path() -> PathBuf {
    vaults_dir().join("vaults.json")
}

/// 获取指定保险库的文件路径
pub fn vault_path(file_name: &str) -> PathBuf {
    vaults_dir().join(file_name)
}

/// 获取配置目录 ~/.cicbyte/apps/byte-pass/config
pub fn config_dir() -> PathBuf {
    data_dir().join("config")
}

/// 获取配置文件路径
pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

// ==================== 保险库注册表 ====================

/// 读取保险库注册表（过滤掉 .bps 文件不存在的条目）
pub fn list_vaults() -> Vec<VaultEntry> {
    let path = registry_path();
    if !path.exists() {
        return Vec::new();
    }
    let vaults: Vec<VaultEntry> = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    // 过滤掉实际文件不存在的条目
    vaults
        .into_iter()
        .filter(|v| vault_path(&v.file).exists())
        .collect()
}

/// 原子写文件：先写临时文件再 rename 覆盖（防写入中途崩溃损坏文件）
/// （std::fs::rename 在 Windows 上带 MOVEFILE_REPLACE_EXISTING，可覆盖已存在目标）
fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// 保存保险库注册表
fn save_registry(vaults: &[VaultEntry]) -> Result<()> {
    let path = registry_path();
    let json = serde_json::to_string_pretty(vaults)?;
    atomic_write(&path, json.as_bytes())
}

/// 注册新保险库条目
pub fn register_vault(name: &str, file_name: &str, hint: &str) -> Result<()> {
    let mut vaults = list_vaults();
    if vaults.iter().any(|v| v.name == name) {
        return Err(Error::Vault(format!("保险库「{}」已存在", name)));
    }
    vaults.push(VaultEntry {
        name: name.to_string(),
        file: file_name.to_string(),
        hint: hint.to_string(),
        created_at: chrono::Utc::now().timestamp(),
    });
    save_registry(&vaults)
}

/// 从注册表移除保险库条目（不删除文件）
pub fn unregister_vault(name: &str) -> Result<()> {
    let mut vaults = list_vaults();
    let original_len = vaults.len();
    vaults.retain(|v| v.name != name);
    if vaults.len() == original_len {
        return Err(Error::Vault(format!("保险库「{}」不存在", name)));
    }
    save_registry(&vaults)
}

/// 删除保险库（从注册表移除 + 安全擦除文件内容后删除）
pub fn delete_vault(name: &str) -> Result<()> {
    let vaults = list_vaults();
    let entry = vaults
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| Error::Vault(format!("保险库「{}」不存在", name)))?;
    let path = vault_path(&entry.file);
    unregister_vault(name)?;
    if path.exists() {
        // 安全擦除：用随机数据覆盖文件内容后再删除
        let len = fs::metadata(&path)?.len() as usize;
        let mut file = fs::OpenOptions::new().write(true).open(&path)?;
        let mut buf = vec![0u8; len.min(8192)];
        let mut remaining = len;
        while remaining > 0 {
            let chunk = remaining.min(buf.len());
            OsRng.fill_bytes(&mut buf[..chunk]);
            file.write_all(&buf[..chunk])?;
            remaining -= chunk;
        }
        file.sync_all()?;
        drop(file);
        fs::remove_file(&path)?;
    }
    // 同步清理 Windows Hello 快速解锁的封存文件（若存在），
    // 避免残留可解密已删除保险库密钥的 DPAPI 副本（CLI 与桌面端共用此路径）
    let seal = config_dir()
        .join("biometric")
        .join(format!("{}.bin", sanitize_filename(name)));
    let _ = fs::remove_file(seal);
    Ok(())
}

/// 检查是否有任何保险库
pub fn has_vaults() -> bool {
    !list_vaults().is_empty()
}

/// 根据名称查找保险库条目
fn find_vault(name: &str) -> Result<VaultEntry> {
    list_vaults()
        .into_iter()
        .find(|v| v.name == name)
        .ok_or_else(|| Error::Vault(format!("保险库「{}」不存在", name)))
}

// ==================== Vault 文件操作 ====================

/// 创建新的保险库
pub fn create_vault(name: &str, password: &str, hint: &str) -> Result<()> {
    // 检查密码强度（硬性策略，见 crypto::meets_password_policy 注释）
    if !crypto::meets_password_policy(password) {
        return Err(Error::WeakPassword(
            "密码强度不足，请使用至少 8 位包含大小写字母、数字和符号的密码".to_string(),
        ));
    }

    // 生成文件名
    let file_name = format!("{}.bps", sanitize_filename(name));
    let path = vault_path(&file_name);

    if path.exists() {
        return Err(Error::Vault(format!("保险库文件已存在: {}", file_name)));
    }

    // 生成 KDF 参数
    let kdf_params = crypto::default_kdf_params();
    let nonce = crypto::generate_nonce();

    // 派生密钥
    let key = crypto::derive_key(password.as_bytes(), &kdf_params)?;

    // 创建空的 Vault 数据
    let vault_data = VaultData {
        entries: Vec::new(),
        categories: Vec::new(),
        tags: Vec::new(),
        common_fields: Vec::new(),
    };

    // 序列化数据
    let plaintext = serde_json::to_vec(&vault_data)?;

    // 加密（key 为 Zeroizing，drop 时自动清零）
    let ciphertext = crypto::encrypt(&key, &nonce, &plaintext)?;

    // 构建 Vault 文件
    let vault_file = VaultFile {
        header: VaultHeader {
            version: VAULT_VERSION,
            revision: 1,
            updated_at: chrono::Utc::now().timestamp(),
            kdf: kdf_params,
            cipher: "xchacha20poly1305".to_string(),
            nonce,
            hint: hint.to_string(),
        },
        ciphertext,
    };

    // 序列化并原子写入（防创建中途崩溃留下半个文件）
    let json = serde_json::to_string_pretty(&vault_file)?;
    atomic_write(&path, json.as_bytes())?;

    // 注册到 vaults.json
    register_vault(name, &file_name, hint)?;

    Ok(())
}

/// 加载 vault 文件
pub fn load_vault(file_name: &str) -> Result<VaultFile> {
    let path = vault_path(file_name);
    if !path.exists() {
        return Err(Error::Vault("vault 文件不存在".to_string()));
    }

    let content = fs::read_to_string(&path)?;
    let vault_file: VaultFile = serde_json::from_str(&content)?;

    // 验证版本
    if vault_file.header.version != VAULT_VERSION {
        return Err(Error::Vault(format!(
            "vault 版本不兼容: 期望 {}, 实际 {}",
            VAULT_VERSION, vault_file.header.version
        )));
    }

    Ok(vault_file)
}

/// 解析保险库明文：优先 VaultData，回退到 Vec<Entry>（兼容旧格式）
fn parse_vault_data(plaintext: &[u8]) -> Result<VaultData> {
    match serde_json::from_slice::<VaultData>(plaintext) {
        Ok(data) => Ok(data),
        Err(_) => {
            let entries: Vec<Entry> = serde_json::from_slice(plaintext)?;
            Ok(VaultData {
                entries,
                categories: Vec::new(),
                tags: Vec::new(),
                common_fields: Vec::new(),
            })
        }
    }
}

/// 解锁 vault（返回数据 + 密钥）
pub fn unlock_vault(name: &str, password: &str) -> Result<UnlockResult> {
    let entry = find_vault(name)?;
    let vault_file = load_vault(&entry.file)?;

    // 派生密钥
    let key = crypto::derive_key(password.as_bytes(), &vault_file.header.kdf)?;

    // 解密
    let plaintext = crypto::decrypt(&key, &vault_file.header.nonce, &vault_file.ciphertext)
        .map_err(|_| Error::Decrypt("密码错误，请重试".to_string()))?;

    Ok(UnlockResult {
        data: parse_vault_data(&plaintext)?,
        master_key: key,
    })
}

/// 使用已派生的主密钥解锁（桌面端 Windows Hello 快速解锁用，跳过 Argon2id 派生）
pub fn unlock_vault_with_key(name: &str, key: &[u8]) -> Result<VaultData> {
    let entry = find_vault(name)?;
    let vault_file = load_vault(&entry.file)?;
    let plaintext = crypto::decrypt(key, &vault_file.header.nonce, &vault_file.ciphertext)
        .map_err(|_| Error::Decrypt("密钥无效或保险库数据已损坏".to_string()))?;
    parse_vault_data(&plaintext)
}

/// 保存前合并：把盘上（其它客户端/CLI 写入）的新变化并入内存数据。
///
/// 规则（按条目对齐，避免整库覆盖丢改动）：
/// - 同 id 双方都有：`updated_at` 新者胜
/// - 仅盘上有：保留（旁路新增，如 CLI 在桌面解锁期间添加的条目）
/// - 仅内存有：保留（本次新增）
/// - categories / tags：并集
///
/// 解密或解析失败（老格式/异常文件）时原样返回，退回整体覆盖的旧行为。
fn merge_with_disk(data: &VaultData, vault_file: &VaultFile, key: &[u8]) -> VaultData {
    let disk: Option<VaultData> = crypto::decrypt(key, &vault_file.header.nonce, &vault_file.ciphertext)
        .ok()
        .and_then(|p| serde_json::from_slice(&p).ok());
    let disk = match disk {
        Some(d) => d,
        None => return data.clone(),
    };

    let mut merged = data.clone();
    for c in disk.categories {
        if !merged.categories.contains(&c) {
            merged.categories.push(c);
        }
    }
    for t in disk.tags {
        if !merged.tags.contains(&t) {
            merged.tags.push(t);
        }
    }
    for df in disk.common_fields {
        match merged.common_fields.iter_mut().find(|f| f.id == df.id) {
            // 旁路新增：其他客户端保存的常用资料，保留
            None => merged.common_fields.push(df),
            // 同 id：最近更新者胜（含软删除墓碑，删除可传播）
            Some(f) => {
                if df.updated_at > f.updated_at {
                    *f = df;
                }
            }
        }
    }
    for de in disk.entries {
        match merged.entries.iter_mut().find(|e| e.id == de.id) {
            // 旁路新增：解锁期间别处添加的条目，保留
            None => merged.entries.push(de),
            // 盘上版本更新（别处的编辑/删除，删除同样以 updated_at 判新）：采用盘上版本
            Some(e) => {
                if de.updated_at > e.updated_at {
                    *e = de;
                }
            }
        }
    }
    merged
}

/// 保存 vault（加密后写入文件，使用原子写入防止数据损坏）
pub fn save_vault(name: &str, data: &VaultData, key: &[u8]) -> Result<()> {
    let entry = find_vault(name)?;
    let vault_file = load_vault(&entry.file)?;
    let nonce = crypto::generate_nonce();

    // 并发写保护：保存前合并盘上其它客户端的变更，避免整库覆盖
    let data = &merge_with_disk(data, &vault_file, key);

    // 序列化数据
    let plaintext = serde_json::to_vec(data)?;

    // 加密
    let ciphertext = crypto::encrypt(key, &nonce, &plaintext)?;

    // 构建新的 Vault 文件
    let new_vault_file = VaultFile {
        header: VaultHeader {
            version: VAULT_VERSION,
            revision: vault_file.header.revision + 1,
            updated_at: chrono::Utc::now().timestamp(),
            kdf: vault_file.header.kdf,
            cipher: "xchacha20poly1305".to_string(),
            nonce,
            hint: vault_file.header.hint,
        },
        ciphertext,
    };

    // 序列化
    let json = serde_json::to_string_pretty(&new_vault_file)?;

    // 原子写入：先写临时文件，sync_all，再 rename 覆盖
    let path = vault_path(&entry.file);
    let tmp_path = path.with_extension("bps.tmp");

    {
        let mut lock = RwLock::new(
            fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&tmp_path)
                .map_err(|e| Error::FileLock(format!("打开临时文件失败: {}", e)))?,
        );
        let mut guard = lock
            .write()
            .map_err(|e| Error::FileLock(format!("获取文件锁失败: {}", e)))?;
        guard
            .write_all(json.as_bytes())
            .map_err(|e| Error::FileLock(format!("写入文件失败: {}", e)))?;
        guard.flush().map_err(|e| Error::FileLock(format!("刷新缓冲区失败: {}", e)))?;
        guard.sync_all().map_err(|e| Error::FileLock(format!("同步磁盘失败: {}", e)))?;
    }
    // guard 和 lock 在此释放，然后原子替换
    // 覆盖前轮换备份（bak1=上一版，三代滚动），失败不阻断保存
    rotate_backups(&path);
    fs::rename(&tmp_path, &path)?;

    Ok(())
}

/// 保存前的备份轮换：<file>.bak1/.bak2/.bak3 三代滚动
/// （bak1 ← 当前文件，bak2 ← bak1，bak3 ← bak2，原 bak3 淘汰）。
/// 任一步失败静默跳过——备份是保护措施，不应阻断正常保存。
fn rotate_backups(path: &std::path::Path) {
    let bak3 = path.with_extension("bps.bak3");
    let bak2 = path.with_extension("bps.bak2");
    let bak1 = path.with_extension("bps.bak1");
    let _ = fs::remove_file(&bak3);
    let _ = fs::rename(&bak2, &bak3);
    let _ = fs::rename(&bak1, &bak2);
    let _ = fs::copy(path, &bak1);
}

/// 检查指定保险库是否存在
pub fn vault_exists(name: &str) -> bool {
    find_vault(name).is_ok()
}

/// 获取 vault 提示信息
pub fn get_hint(name: &str) -> Result<String> {
    let entry = find_vault(name)?;
    let vault_file = load_vault(&entry.file)?;
    Ok(vault_file.header.hint)
}

/// 加载用户配置
pub fn load_config() -> Config {
    let path = config_path();
    if !path.exists() {
        return Config::default();
    }

    fs::read_to_string(&path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

/// 保存用户配置
pub fn save_config(config: &Config) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(config)?;
    fs::write(&path, json)?;
    Ok(())
}

/// 导入保险库文件（复制到数据目录 + 注册）
pub fn import_vault(source_path: &str, name: &str) -> Result<()> {
    let source = std::path::Path::new(source_path);
    if !source.exists() {
        return Err(Error::Vault("源文件不存在".to_string()));
    }

    // 验证文件是否为合法的 vault 文件
    let content = fs::read_to_string(source)?;
    let _vault_file: VaultFile = serde_json::from_str(&content)
        .map_err(|_| Error::Vault("无效的保险库文件格式".to_string()))?;

    // 生成目标文件名
    let file_name = format!("{}.bps", sanitize_filename(name));
    let dest = vault_path(&file_name);

    if dest.exists() {
        return Err(Error::Vault(format!("保险库文件已存在: {}", file_name)));
    }

    // 确保目录存在
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }

    // 复制文件
    fs::copy(source, &dest)?;

    // 注册到 vaults.json
    let hint = _vault_file.header.hint.clone();
    register_vault(name, &file_name, &hint)?;

    Ok(())
}

/// 修改保险库密码，返回新密钥（调用方需更新内存中的 master_key）
pub fn change_password(name: &str, old_password: &str, new_password: &str) -> Result<zeroize::Zeroizing<Vec<u8>>> {
    // 验证新密码强度（硬性策略，见 crypto::meets_password_policy 注释）
    if !crypto::meets_password_policy(new_password) {
        return Err(Error::WeakPassword(
            "新密码强度不足，请使用至少 8 位包含大小写字母、数字和符号的密码".to_string(),
        ));
    }

    // 用旧密码解锁，验证旧密码正确性
    let unlock_result = unlock_vault(name, old_password)?;

    // 用新密码派生新密钥
    let entry = find_vault(name)?;
    let vault_file = load_vault(&entry.file)?;
    let new_kdf = crypto::default_kdf_params();
    let new_key = crypto::derive_key(new_password.as_bytes(), &new_kdf)?;

    // 用新密钥加密
    let nonce = crypto::generate_nonce();
    let plaintext = serde_json::to_vec(&unlock_result.data)?;
    let ciphertext = crypto::encrypt(&new_key, &nonce, &plaintext)?;

    // 构建新的 Vault 文件（更新 KDF 参数和密文）
    let new_vault_file = VaultFile {
        header: VaultHeader {
            version: VAULT_VERSION,
            revision: vault_file.header.revision + 1,
            updated_at: chrono::Utc::now().timestamp(),
            kdf: new_kdf,
            cipher: "xchacha20poly1305".to_string(),
            nonce,
            hint: vault_file.header.hint,
        },
        ciphertext,
    };

    // 原子写入
    let json = serde_json::to_string_pretty(&new_vault_file)?;
    let path = vault_path(&entry.file);
    let tmp_path = path.with_extension("bps.tmp");

    {
        let mut lock = RwLock::new(
            fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&tmp_path)
                .map_err(|e| Error::FileLock(format!("打开临时文件失败: {}", e)))?,
        );
        let mut guard = lock
            .write()
            .map_err(|e| Error::FileLock(format!("获取文件锁失败: {}", e)))?;
        guard
            .write_all(json.as_bytes())
            .map_err(|e| Error::FileLock(format!("写入文件失败: {}", e)))?;
        guard.flush().map_err(|e| Error::FileLock(format!("刷新缓冲区失败: {}", e)))?;
        guard.sync_all().map_err(|e| Error::FileLock(format!("同步磁盘失败: {}", e)))?;
    }
    // guard 和 lock 在此释放，然后原子替换
    fs::rename(&tmp_path, &path)?;

    Ok(new_key)
}

/// 清理文件名（移除不安全字符）
pub fn sanitize_filename(name: &str) -> String {
    // 处理空字符串
    if name.is_empty() {
        return "unnamed".to_string();
    }

    let sanitized: String = name
        .chars()
        .map(|c| match c {
            // 移除控制字符和不安全字符
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'..='\x1f' => '_',
            c => c,
        })
        .collect();

    // 移除首尾空格和点
    let trimmed = sanitized.trim_matches(|c| c == ' ' || c == '.');

    // 处理 Windows 保留名称
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5",
        "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4",
        "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let upper = trimmed.to_uppercase();
    if reserved.contains(&upper.as_str()) {
        return format!("_{}", trimmed);
    }

    // 处理以点开头的隐藏文件
    if trimmed.starts_with('.') {
        return format!("_{}", trimmed);
    }

    // 如果结果为空，返回默认名称
    if trimmed.is_empty() {
        return "unnamed".to_string();
    }

    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("个人"), "个人");
        assert_eq!(sanitize_filename("a/b:c"), "a_b_c");
    }

    fn entry(id: &str, title: &str, updated_at: i64, deleted: bool) -> Entry {
        Entry {
            id: id.into(),
            title: title.into(),
            username: String::new(),
            password: String::new(),
            url: String::new(),
            note: String::new(),
            totp_secret: String::new(),
            category: String::new(),
            tags: vec![],
            favorite: false,
            archived: false,
            deleted,
            deleted_at: if deleted { Some(updated_at) } else { None },
            created_at: 0,
            updated_at,
        }
    }

    /// 构造一个加密后的盘上 VaultFile（与 save_vault 的文件布局一致）
    fn encrypted_disk(data: &VaultData, key: &[u8]) -> VaultFile {
        let nonce = crypto::generate_nonce();
        let ciphertext = crypto::encrypt(key, &nonce, &serde_json::to_vec(data).unwrap()).unwrap();
        VaultFile {
            header: VaultHeader {
                version: 1,
                revision: 5,
                updated_at: 0,
                kdf: KdfParams {
                    algorithm: "argon2id".into(),
                    salt: vec![],
                    mem_cost: 0,
                    time_cost: 0,
                    parallelism: 0,
                },
                cipher: "xchacha20poly1305".into(),
                nonce,
                hint: String::new(),
            },
            ciphertext,
        }
    }

    /// 并发写合并：内存编辑胜过盘上旧值、旁路新增保留、盘上删除让位、并集
    #[test]
    fn test_merge_with_disk() {
        let key = [7u8; 32];
        let mem = VaultData {
            entries: vec![
                entry("a", "A-内存新编辑", 100, false),
                entry("c", "C-仅内存新增", 10, false),
                entry("d", "D-内存旧值", 50, false),
            ],
            categories: vec!["工作".into()],
            tags: vec!["t1".into()],
            common_fields: vec![
                CommonField { id: "f1".into(), kind: "email".into(), label: "个人".into(), value: "mem@example.com".into(), deleted: false, created_at: 1, updated_at: 100 },
                CommonField { id: "f2".into(), kind: "phone".into(), label: "".into(), value: "13800000000".into(), deleted: false, created_at: 1, updated_at: 50 },
            ],
        };
        let disk = VaultData {
            entries: vec![
                entry("a", "A-盘上旧编辑", 50, false),
                entry("b", "B-旁路新增", 60, false),
                entry("d", "D-盘上已删除", 90, true),
            ],
            categories: vec!["生活".into()],
            tags: vec!["t2".into()],
            common_fields: vec![
                CommonField { id: "f1".into(), kind: "email".into(), label: "旧".into(), value: "old@example.com".into(), deleted: false, created_at: 1, updated_at: 60 },
                CommonField { id: "f2".into(), kind: "phone".into(), label: "".into(), value: "13800000000".into(), deleted: true, created_at: 1, updated_at: 90 },
                CommonField { id: "f3".into(), kind: "username".into(), label: "旁路".into(), value: "disk-user".into(), deleted: false, created_at: 1, updated_at: 70 },
            ],
        };
        let disk_file = encrypted_disk(&disk, &key);

        let merged = merge_with_disk(&mem, &disk_file, &key);
        let find = |id: &str| merged.entries.iter().find(|e| e.id == id).unwrap();

        // 同 id：updated_at 新者胜
        assert_eq!(find("a").title, "A-内存新编辑");
        // 仅盘上有：旁路新增保留
        assert_eq!(find("b").title, "B-旁路新增");
        // 仅内存有：保留
        assert_eq!(find("c").title, "C-仅内存新增");
        // 盘上删除（90 > 50）：内存旧值让位为已删除
        assert!(find("d").deleted, "盘上更新的删除应胜过内存旧值");
        // categories/tags 并集
        assert!(merged.categories.contains(&"工作".to_string()));
        assert!(merged.categories.contains(&"生活".to_string()));
        assert!(merged.tags.contains(&"t1".to_string()));
        assert!(merged.tags.contains(&"t2".to_string()));
        assert_eq!(merged.entries.len(), 4);
        // 常用资料：同 id 最近更新者胜（含删除墓碑），单侧新增保留
        let field = |id: &str| merged.common_fields.iter().find(|f| f.id == id).unwrap();
        assert_eq!(field("f1").value, "mem@example.com");
        assert!(field("f2").deleted, "盘上较新的删除应胜过内存旧值");
        assert_eq!(field("f3").value, "disk-user");
        assert_eq!(merged.common_fields.len(), 3);
    }

    /// 盘上文件解不开（密钥不符/损坏）：退回整库覆盖行为，不 panic
    #[test]
    fn test_merge_with_disk_undecryptable_falls_back() {
        let key = [7u8; 32];
        let mem = VaultData { entries: vec![entry("a", "A", 1, false)], categories: vec![], tags: vec![], common_fields: vec![] };
        let disk_file = encrypted_disk(&mem, &[9u8; 32]); // 用别的钥匙加密
        let merged = merge_with_disk(&mem, &disk_file, &key);
        assert_eq!(merged.entries.len(), 1);
        assert_eq!(merged.entries[0].title, "A");
    }
}
