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

/// CSV 友好版本（tags 转为逗号分隔字符串；字段经公式注入转义，故为拥有型 String）
#[derive(Serialize)]
struct CsvEntry {
    title: String,
    username: String,
    password: String,
    url: String,
    note: String,
    totp_secret: String,
    category: String,
    tags: String,
    favorite: bool,
    created_at: i64,
    updated_at: i64,
}

impl From<&ExportEntry> for CsvEntry {
    fn from(e: &ExportEntry) -> Self {
        /// 防公式注入：以 = + - @ 开头的字段在 Excel/WPS 中会被当公式执行，
        /// 导出时统一加单引号前缀（业界惯例），导入侧反向剥离
        fn esc(s: &str) -> String {
            if s.starts_with(['=', '+', '-', '@']) {
                format!("'{}", s)
            } else {
                s.to_string()
            }
        }
        Self {
            title: esc(&e.title),
            username: esc(&e.username),
            password: esc(&e.password),
            url: esc(&e.url),
            note: esc(&e.note),
            totp_secret: esc(&e.totp_secret),
            category: esc(&e.category),
            tags: esc(&e.tags.join(",")),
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
        }        ExportFormat::EncryptedJson => {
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

/// 从文件导入条目（加密导出文件需提供导出时的密码）
pub fn import_entries(path: &Path, password: Option<&str>) -> Result<Vec<ImportResult>> {
    let content = fs::read_to_string(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "json" => import_json(&content, password),
        "csv" => import_csv(path),
        _ => Err(Error::Vault(format!("不支持的文件格式: .{}", ext))),
    }
}

/// 加密导出信封（与 ExportFormat::EncryptedJson 的输出对应）
#[derive(Deserialize)]
struct EncryptedEnvelope {
    kdf: crate::model::KdfParams,
    nonce: String,
    ciphertext: String,
}

/// 快速探测是否为加密导出文件（避免与明文 ExportData 的解析歧义）
fn is_encrypted_envelope(content: &str) -> bool {
    content.contains("\"encrypted-json\"") && content.contains("\"ciphertext\"")
}

/// 解密加密导出文件
fn decrypt_envelope(content: &str, password: &str) -> Result<ExportData> {
    use base64::Engine;
    let env: EncryptedEnvelope = serde_json::from_str(content)
        .map_err(|e| Error::Vault(format!("加密文件解析失败: {}", e)))?;
    let engine = base64::engine::general_purpose::STANDARD;
    let nonce = engine
        .decode(&env.nonce)
        .map_err(|e| Error::Vault(format!("nonce 解码失败: {}", e)))?;
    let ciphertext = engine
        .decode(&env.ciphertext)
        .map_err(|e| Error::Vault(format!("密文解码失败: {}", e)))?;

    let key = crate::crypto::derive_key(password.as_bytes(), &env.kdf)?;
    let plaintext = crate::crypto::decrypt(&key, &nonce, &ciphertext)
        .map_err(|_| Error::Decrypt("导出密码错误或文件已损坏".to_string()))?;

    serde_json::from_slice(&plaintext).map_err(|e| Error::Vault(format!("解密后数据解析失败: {}", e)))
}

/// 常量错误片段：供前端识别"需要密码"并弹出输入框
pub const ERR_NEED_PASSWORD: &str = "该文件为加密导出，需要提供导出密码";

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

fn import_json(content: &str, password: Option<&str>) -> Result<Vec<ImportResult>> {
    // 加密导出文件：先解密再走标准解析
    let data: ExportData = if is_encrypted_envelope(content) {
        let password = password
            .ok_or_else(|| Error::Vault(format!("{}「{}」", ERR_NEED_PASSWORD, "encrypted-json")))?;
        decrypt_envelope(content, password)?
    } else {
        serde_json::from_str(content)
            .map_err(|e| Error::Vault(format!("JSON 解析失败: {}", e)))?
    };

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
        /// 剥离导出时的公式注入转义（' 前缀仅当后随 = + - @）
        fn unesc(s: String) -> String {
            let mut chars = s.chars();
            if let (Some('\''), Some(c)) = (chars.next(), chars.next()) {
                if c == '=' || c == '+' || c == '-' || c == '@' {
                    let mut out = String::with_capacity(s.len());
                    out.push(c);
                    out.push_str(chars.as_str());
                    return out;
                }
            }
            s
        }
        let tags = if self.tags.is_empty() {
            Vec::new()
        } else {
            self.tags
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .map(unesc)
                .collect()
        };
        crate::model::EntryInput {
            title: unesc(self.title),
            username: unesc(self.username),
            password: unesc(self.password),
            url: unesc(self.url),
            note: unesc(self.note),
            totp_secret: unesc(self.totp_secret),
            category: unesc(self.category),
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

/// 将导入的条目转换为 EntryInput（用于合并到现有数据；加密文件需密码）
pub fn parse_import_entries(path: &Path, password: Option<&str>) -> Result<Vec<crate::model::EntryInput>> {
    let content = fs::read_to_string(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let data: ExportData = match ext.as_str() {
        "json" => {
            if is_encrypted_envelope(&content) {
                let password = password.ok_or_else(|| {
                    Error::Vault(format!("{}「{}」", ERR_NEED_PASSWORD, "encrypted-json"))
                })?;
                decrypt_envelope(&content, password)?
            } else {
                serde_json::from_str(&content)
                    .map_err(|e| Error::Vault(format!("JSON 解析失败: {}", e)))?
            }
        }
        "csv" => {
            return {
                let mut rdr = csv::Reader::from_path(&path)
                    .map_err(|e| Error::Vault(format!("CSV 读取失败: {}", e)))?;
                let mut entries = Vec::new();
                for result in rdr.deserialize::<CsvImportEntry>() {
                    if let Ok(e) = result {
                        entries.push(e.to_entry_input());
                    }
                }
                Ok(entries)
            };
        }
        _ => return Err(Error::Vault(format!("不支持的文件格式: .{}", ext))),
    };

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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> Vec<Entry> {
        vec![Entry {
            id: "t1".into(),
            title: "=HYPERLINK(\"http://evil\")".into(),
            username: "user@test.com".into(),
            password: "Pass!123".into(),
            url: "+http://x".into(),
            note: "@sum(A1)".into(),
            totp_secret: String::new(),
            category: "-cat".into(),
            tags: vec!["=tag".into()],
            favorite: false,
            archived: false,
            deleted: false, deleted_at: None,
            created_at: 0,
            updated_at: 0,
        }]
    }

    #[test]
    fn test_encrypted_export_import_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("backup.json");

        let entries = sample_entries();
        export_entries(&entries, ExportFormat::EncryptedJson, &path, Some("ExpPass!2026")).unwrap();

        // 未提供密码 → 明确报"需要导出密码"
        let err = import_entries(&path, None).unwrap_err().to_string();
        assert!(err.contains("需要提供导出密码"), "实际: {}", err);

        // 错误密码 → 解密失败
        let err = import_entries(&path, Some("wrong")).unwrap_err().to_string();
        assert!(err.contains("密码错误") || err.contains("损坏"), "实际: {}", err);

        // 正确密码 → 条目数一致，且可转入 EntryInput（parse_import_entries 同样解密）
        let results = import_entries(&path, Some("ExpPass!2026")).unwrap();
        assert_eq!(results.len(), 1);
        let parsed = parse_import_entries(&path, Some("ExpPass!2026")).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "=HYPERLINK(\"http://evil\")");
    }

    #[test]
    fn test_csv_formula_injection_escaped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.csv");

        let entries = sample_entries();
        export_entries(&entries, ExportFormat::Csv, &path, None).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        // 危险前缀字段全部带 ' 转义
        assert!(content.contains("'=HYPERLINK"));
        assert!(content.contains("'+http://x"));
        assert!(content.contains("'@sum(A1)"));
        assert!(content.contains("'-cat"));
        assert!(content.contains("'=tag"));
        // 不含未转义的裸公式开头
        assert!(!content.contains(",=HYPERLINK"));

        // 导入侧剥离转义后还原原文
        let parsed = parse_import_entries(&path, None).unwrap();
        assert_eq!(parsed[0].title, "=HYPERLINK(\"http://evil\")");
        assert_eq!(parsed[0].url, "+http://x");
        assert_eq!(parsed[0].note, "@sum(A1)");
        assert_eq!(parsed[0].category, "-cat");
        assert_eq!(parsed[0].tags, vec!["=tag".to_string()]);
    }
}
