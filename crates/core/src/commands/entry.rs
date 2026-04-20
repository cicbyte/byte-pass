//! 条目 CRUD 与搜索

use uuid::Uuid;
use crate::error::{Error, Result};
use crate::model::*;

pub fn add_entry(entries: &mut Vec<Entry>, input: EntryInput) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp();
    entries.push(Entry {
        id: id.clone(), title: input.title, username: input.username,
        password: input.password, url: input.url, note: input.note,
        totp_secret: input.totp_secret, category: input.category,
        tags: input.tags, favorite: false, archived: false,
        created_at: now, updated_at: now,
    });
    Ok(id)
}

pub fn update_entry(entries: &mut Vec<Entry>, id: &str, input: EntryInput) -> Result<()> {
    let entry = entries.iter_mut().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.title = input.title;
    entry.username = input.username;
    entry.password = input.password;
    entry.url = input.url;
    entry.note = input.note;
    entry.totp_secret = input.totp_secret;
    entry.category = input.category;
    entry.tags = input.tags;
    entry.updated_at = chrono::Utc::now().timestamp();
    Ok(())
}

pub fn delete_entry(entries: &mut Vec<Entry>, id: &str) -> Result<()> {
    let index = entries.iter().position(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entries.remove(index);
    Ok(())
}

pub fn get_entry_by_id<'a>(entries: &'a [Entry], id: &str) -> Result<&'a Entry> {
    entries.iter().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))
}

pub fn search_entries(entries: &[Entry], query: &SearchQuery) -> Vec<Entry> {
    let keyword = query.keyword.to_lowercase();
    entries.iter().filter(|entry| {
        if entry.archived && !query.include_archived { return false; }
        let keyword_match = keyword.is_empty()
            || entry.title.to_lowercase().contains(&keyword)
            || entry.username.to_lowercase().contains(&keyword)
            || entry.url.to_lowercase().contains(&keyword)
            || entry.note.to_lowercase().contains(&keyword)
            || entry.category.to_lowercase().contains(&keyword)
            || entry.tags.iter().any(|t| t.to_lowercase().contains(&keyword));
        let category_match = query.category.as_ref().map(|c| entry.category == *c).unwrap_or(true);
        keyword_match && category_match
    }).cloned().collect()
}
