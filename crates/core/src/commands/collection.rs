//! 收藏与归档

use crate::error::{Error, Result};
use crate::model::Entry;

pub fn toggle_favorite(entries: &mut [Entry], id: &str) -> Result<bool> {
    let entry = entries.iter_mut().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.favorite = !entry.favorite;
    entry.updated_at = chrono::Utc::now().timestamp();
    Ok(entry.favorite)
}

pub fn get_favorites(entries: &[Entry]) -> Vec<Entry> {
    entries.iter().filter(|e| e.favorite && !e.deleted).cloned().collect()
}

pub fn toggle_archive(entries: &mut [Entry], id: &str) -> Result<bool> {
    let entry = entries.iter_mut().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.archived = !entry.archived;
    entry.updated_at = chrono::Utc::now().timestamp();
    Ok(entry.archived)
}

pub fn get_archived(entries: &[Entry]) -> Vec<Entry> {
    entries.iter().filter(|e| e.archived && !e.deleted).cloned().collect()
}
