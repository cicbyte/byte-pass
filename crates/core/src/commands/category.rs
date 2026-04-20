//! 分类管理

use crate::error::{Error, Result};
use crate::model::Entry;

pub fn get_all_categories(categories: &[String], entries: &[Entry]) -> Vec<String> {
    let mut all: Vec<String> = categories.to_vec();
    for e in entries {
        if !e.category.is_empty() && !all.contains(&e.category) {
            all.push(e.category.clone());
        }
    }
    all.sort();
    all.dedup();
    all
}

pub fn add_category(categories: &mut Vec<String>, name: &str) -> Result<()> {
    let name = name.trim().to_string();
    if name.is_empty() { return Err(Error::Vault("分类名称不能为空".to_string())); }
    if name.len() > 50 { return Err(Error::Vault("分类名称不能超过 50 字符".to_string())); }
    if categories.contains(&name) { return Err(Error::Vault("分类已存在".to_string())); }
    categories.push(name);
    Ok(())
}

pub fn rename_category(categories: &mut Vec<String>, entries: &mut Vec<Entry>, old_name: &str, new_name: &str) -> Result<()> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty() { return Err(Error::Vault("分类名称不能为空".to_string())); }
    if new_name.len() > 50 { return Err(Error::Vault("分类名称不能超过 50 字符".to_string())); }
    if old_name != new_name && categories.contains(&new_name) {
        return Err(Error::Vault("目标分类名已存在".to_string()));
    }
    if let Some(pos) = categories.iter().position(|c| c == old_name) {
        categories[pos] = new_name.clone();
    }
    for entry in entries.iter_mut() {
        if entry.category == old_name {
            entry.category = new_name.clone();
            entry.updated_at = chrono::Utc::now().timestamp();
        }
    }
    Ok(())
}

pub fn delete_category(categories: &mut Vec<String>, entries: &mut Vec<Entry>, name: &str) -> Result<()> {
    let original_len = categories.len();
    categories.retain(|c| c != name);
    if categories.len() == original_len { return Err(Error::Vault("分类不存在".to_string())); }
    for entry in entries.iter_mut() {
        if entry.category == name {
            entry.category = String::new();
            entry.updated_at = chrono::Utc::now().timestamp();
        }
    }
    Ok(())
}
