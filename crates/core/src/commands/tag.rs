//! 标签管理

use crate::error::{Error, Result};
use crate::model::Entry;

pub fn get_all_tags(tags: &[String], entries: &[Entry]) -> Vec<String> {
    let mut all: Vec<String> = tags.to_vec();
    for e in entries {
        for t in &e.tags {
            if !t.is_empty() && !all.contains(t) { all.push(t.clone()); }
        }
    }
    all.sort();
    all.dedup();
    all
}

pub fn add_tag(tags: &mut Vec<String>, name: &str) -> Result<()> {
    let name = name.trim().to_string();
    if name.is_empty() { return Err(Error::Vault("标签名称不能为空".to_string())); }
    if name.len() > 30 { return Err(Error::Vault("标签名称不能超过 30 字符".to_string())); }
    if tags.contains(&name) { return Err(Error::Vault("标签已存在".to_string())); }
    tags.push(name);
    Ok(())
}

pub fn rename_tag(tags: &mut Vec<String>, entries: &mut [Entry], old_name: &str, new_name: &str) -> Result<()> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty() { return Err(Error::Vault("标签名称不能为空".to_string())); }
    if new_name.len() > 30 { return Err(Error::Vault("标签名称不能超过 30 字符".to_string())); }
    if old_name != new_name && tags.contains(&new_name) {
        return Err(Error::Vault("目标标签名已存在".to_string()));
    }
    if let Some(pos) = tags.iter().position(|t| t == old_name) { tags[pos] = new_name.clone(); }
    for entry in entries.iter_mut() {
        for tag in entry.tags.iter_mut() {
            if *tag == old_name { *tag = new_name.clone(); }
        }
    }
    Ok(())
}

pub fn delete_tag(tags: &mut Vec<String>, entries: &mut [Entry], name: &str) -> Result<()> {
    let original_len = tags.len();
    tags.retain(|t| t != name);
    if tags.len() == original_len { return Err(Error::Vault("标签不存在".to_string())); }
    for entry in entries.iter_mut() { entry.tags.retain(|t| t != name); }
    Ok(())
}
