//! 数据导入导出

use crate::error::{Error, Result};
use crate::model::Entry;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// 导出格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExportFormat {
    Json,
    Csv,
    EncryptedJson, // 加密 JSON 格式
}

/// 导出数据结构（JSON 格式）
#[derive(Debug, Serialize, Deserialize)]
pub struct ExportData {
    pub version: u32,
    pub exported_at: String,
    pub entries: Vec<ExportEntry>,
}

/// 导出条目（明文，不含内部 id）
#[derive(Debug, Serialize, Deserialize)]
pub struct ExportEntry {
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub note: String,
    pub totp_secret: String,
    pub category: String,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

/// CSV 友好版本（tags 转为逗号分隔字符串）
#[derive(Serialize)]
struct CsvEntry<'a> {
    title: &'a str,
    username: &'a str,
    password: &'a str,
    url: &'a str,
    note: &'a str,
    totp_secret: &'a str,
    category: &'a str,
    tags: String,
    favorite: bool,
    created_at: i64,
    updated_at: i64,
}

impl<'a> From<&'a ExportEntry> for CsvEntry<'a> {
    fn from(e: &'a ExportEntry) -> Self {
        Self {
            title: &e.title,
            username: &e.username,
            password: &e.password,
            url: &e.url,
            note: &e.note,
            totp_secret: &e.totp_secret,
            category: &e.category,
            tags: e.tags.join(","),
            favorite: e.favorite,
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}

impl From<&Entry> for ExportEntry {
    fn from(e: &Entry) -> Self {
        Self {
            title: e.title.clone(),
            username: e.username.clone(),
            password: e.password.clone(),
            url: e.url.clone(),
            note: e.note.clone(),
            totp_secret: e.totp_secret.clone(),
            category: e.category.clone(),
            tags: e.tags.clone(),
            favorite: e.favorite,
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}

/// 导出条目到文件
pub fn export_entries(entries: &[Entry], format: ExportFormat, path: &Path, password: Option<&str>) -> Result<usize> {
    let export_entries: Vec<ExportEntry> = entries.iter().map(ExportEntry::from).collect();
    let count = export_entries.len();

    match format {
        ExportFormat::Json => {
            let data = ExportData {
                version: 1,
                exported_at: chrono::Utc::now().to_rfc3339(),
                entries: export_entries,
            };
            let json = serde_json::to_string_pretty(&data)?;
            fs::write(path, json)?;
        }
        ExportFormat::Csv => {
            let mut wtr = csv::Writer::from_path(path)
                .map_err(|e| Error::Vault(format!("创建 CSV 写入器失败: {}", e)))?;
            for entry in &export_entries {
                let csv_entry = CsvEntry::from(entry);
                wtr.serialize(csv_entry)
                    .map_err(|e| Error::Vault(format!("CSV 序列化失败: {}", e)))?;
            }
            wtr.flush()
                .map_err(|e| Error::Vault(format!("CSV 刷新失败: {}", e)))?;
        }
        ExportFormat::EncryptedJson => {
            let password = password.ok_or_else(|| Error::Vault("加密导出需要提供密码".to_string()))?;
            let data = ExportData {
                version: 1,
                exported_at: chrono::Utc::now().to_rfc3339(),
                entries: export_entries,
            };
            let json = serde_json::to_string(&data)?;

            // 使用 Argon2id 派生密钥
            let kdf_params = crate::crypto::default_kdf_params();
            let key = crate::crypto::derive_key(password.as_bytes(), &kdf_params)?;
            let nonce = crate::crypto::generate_nonce();

            // 加密数据
            let ciphertext = crate::crypto::encrypt(&key, &nonce, json.as_bytes())?;

            // 构建加密导出文件
            use base64::Engine;
            let encrypted_data = serde_json::json!({
                "version": 1,
                "format": "encrypted-json",
                "exported_at": chrono::Utc::now().to_rfc3339(),
                "kdf": kdf_params,
                "cipher": "xchacha20poly1305",
                "nonce": base64::engine::general_purpose::STANDARD.encode(&nonce),
                "ciphertext": base64::engine::general_purpose::STANDARD.encode(&ciphertext),
            });

            let output = serde_json::to_string_pretty(&encrypted_data)?;
            fs::write(path, output)?;
        }
    }

    Ok(count)
}

/// 从文件导入条目
pub fn import_entries(path: &Path) -> Result<Vec<ImportResult>> {
    let content = fs::read_to_string(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "json" => import_json(&content),
        "csv" => import_csv(path),
        _ => Err(Error::Vault(format!("不支持的文件格式: .{}", ext))),
    }
}

/// 导入结果
#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub title: String,
    pub username: String,
    pub status: ImportStatus,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ImportStatus {
    Imported,
    Skipped(String),
}

fn import_json(content: &str) -> Result<Vec<ImportResult>> {
    // 尝试解析为 ExportData 格式
    let data: ExportData = serde_json::from_str(content)
        .map_err(|e| Error::Vault(format!("JSON 解析失败: {}", e)))?;

    let mut results = Vec::new();
    for entry in &data.entries {
        results.push(ImportResult {
            title: entry.title.clone(),
            username: entry.username.clone(),
            status: ImportStatus::Imported,
        });
    }
    Ok(results)
}

/// CSV 导入用结构（tags 为逗号分隔字符串）
#[derive(Deserialize)]
#[allow(dead_code)] // favorite/created_at/updated_at 用于 CSV 反序列化但不转入 EntryInput
struct CsvImportEntry {
    title: String,
    username: String,
    password: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    totp_secret: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    tags: String,
    #[serde(default)]
    favorite: bool,
    #[serde(default)]
    created_at: i64,
    #[serde(default)]
    updated_at: i64,
}

impl CsvImportEntry {
    fn to_entry_input(self) -> crate::model::EntryInput {
        let tags = if self.tags.is_empty() {
            Vec::new()
        } else {
            self.tags.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
        };
        crate::model::EntryInput {
            title: self.title,
            username: self.username,
            password: self.password,
            url: self.url,
            note: self.note,
            totp_secret: self.totp_secret,
            category: self.category,
            tags,
        }
    }
}

fn import_csv(path: &Path) -> Result<Vec<ImportResult>> {
    let mut rdr = csv::Reader::from_path(path)
        .map_err(|e| Error::Vault(format!("CSV 读取失败: {}", e)))?;

    let mut results = Vec::new();
    for result in rdr.deserialize::<CsvImportEntry>() {
        match result {
            Ok(entry) => {
                results.push(ImportResult {
                    title: entry.title,
                    username: entry.username,
                    status: ImportStatus::Imported,
                });
            }
            Err(e) => {
                results.push(ImportResult {
                    title: "(解析失败)".to_string(),
                    username: String::new(),
                    status: ImportStatus::Skipped(e.to_string()),
                });
            }
        }
    }
    Ok(results)
}

/// 将导入的条目转换为 EntryInput（用于合并到现有数据）
pub fn parse_import_entries(path: &Path) -> Result<Vec<crate::model::EntryInput>> {
    let content = fs::read_to_string(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "json" => {
            let data: ExportData = serde_json::from_str(&content)
                .map_err(|e| Error::Vault(format!("JSON 解析失败: {}", e)))?;
            Ok(data
                .entries
                .into_iter()
                .map(|e| crate::model::EntryInput {
                    title: e.title,
                    username: e.username,
                    password: e.password,
                    url: e.url,
                    note: e.note,
                    totp_secret: e.totp_secret,
                    category: e.category,
                    tags: e.tags,
                })
                .collect())
        }
        "csv" => {
            let mut rdr = csv::Reader::from_path(&path)
                .map_err(|e| Error::Vault(format!("CSV 读取失败: {}", e)))?;
            let mut entries = Vec::new();
            for result in rdr.deserialize::<CsvImportEntry>() {
                if let Ok(e) = result {
                    entries.push(e.to_entry_input());
                }
            }
            Ok(entries)
        }
        _ => Err(Error::Vault(format!("不支持的文件格式: .{}", ext))),
    }
}
