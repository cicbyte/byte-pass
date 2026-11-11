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
        tags: input.tags, favorite: input.favorite, archived: false,
        deleted: false, deleted_at: None,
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

/// 删除条目（软删除：移入回收站，可恢复）
///
/// 同时推进 updated_at：并发写合并按 updated_at 判新旧，删除必须比
/// 之前的最后一次编辑"更新"，才能在他端旧内存保存时胜出。
pub fn delete_entry(entries: &mut Vec<Entry>, id: &str) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let entry = entries.iter_mut().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.deleted = true;
    entry.deleted_at = Some(now);
    entry.updated_at = now;
    Ok(())
}

/// 从回收站恢复条目（同样推进 updated_at，压过删除时间戳）
pub fn restore_entry(entries: &mut Vec<Entry>, id: &str) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let entry = entries.iter_mut().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.deleted = false;
    entry.deleted_at = None;
    entry.updated_at = now;
    Ok(())
}

/// 彻底删除条目（不可恢复）
pub fn purge_entry(entries: &mut Vec<Entry>, id: &str) -> Result<()> {
    let index = entries.iter().position(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entries.remove(index);
    Ok(())
}

/// 回收站列表（按删除时间倒序）
pub fn list_trash(entries: &[Entry]) -> Vec<Entry> {
    let mut trashed: Vec<Entry> = entries.iter().filter(|e| e.deleted).cloned().collect();
    trashed.sort_by(|a, b| b.deleted_at.cmp(&a.deleted_at));
    trashed
}

/// 清空回收站（返回清除数量）
pub fn empty_trash(entries: &mut Vec<Entry>) -> usize {
    let before = entries.len();
    entries.retain(|e| !e.deleted);
    before - entries.len()
}

pub fn get_entry_by_id<'a>(entries: &'a [Entry], id: &str) -> Result<&'a Entry> {
    entries.iter().find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))
}

pub fn search_entries(entries: &[Entry], query: &SearchQuery) -> Vec<Entry> {
    let keyword = query.keyword.to_lowercase();
    entries.iter().filter(|entry| {
        // 回收站条目在任何常规视图都不出现（包括含归档的查询）
        if entry.deleted { return false; }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::collection::{get_archived, get_favorites};

    fn entry(id: &str, title: &str) -> Entry {
        Entry {
            id: id.into(), title: title.into(), username: String::new(),
            password: String::new(), url: String::new(), note: String::new(),
            totp_secret: String::new(), category: String::new(), tags: vec![],
            favorite: false, archived: false, deleted: false, deleted_at: None,
            created_at: 0, updated_at: 0,
        }
    }

    fn input(title: &str) -> EntryInput {
        EntryInput { title: title.into(), username: String::new(), password: String::new(),
            url: String::new(), note: String::new(), totp_secret: String::new(),
            category: String::new(), tags: vec![], favorite: false }
    }

    #[test]
    fn test_soft_delete_and_filters() {
        let mut entries = vec![entry("1", "A"), entry("2", "B")];
        delete_entry(&mut entries, "1").unwrap();

        // 常规搜索不含已删条目
        let found = search_entries(&entries, &SearchQuery { keyword: String::new(), category: None, include_archived: true });
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "2");

        // 收藏/归档同样排除
        entries[0].favorite = true;
        entries[0].archived = true;
        assert!(get_favorites(&entries).is_empty());
        assert!(get_archived(&entries).is_empty());
    }

    #[test]
    fn test_trash_restore_purge_empty() {
        let mut entries = vec![entry("1", "A"), entry("2", "B"), entry("3", "C")];
        delete_entry(&mut entries, "1").unwrap();
        delete_entry(&mut entries, "3").unwrap();

        let trash = list_trash(&entries);
        assert_eq!(trash.len(), 2);

        // 恢复后回到常规视图
        restore_entry(&mut entries, "1").unwrap();
        assert!(!entries[0].deleted);
        assert!(entries[0].deleted_at.is_none());
        let found = search_entries(&entries, &SearchQuery { keyword: String::new(), category: None, include_archived: false });
        assert_eq!(found.len(), 2);

        // 彻底删除 / 清空回收站
        purge_entry(&mut entries, "3").unwrap();
        assert_eq!(entries.len(), 2);
        let removed = empty_trash(&mut entries);
        assert_eq!(removed, 0, "回收站已空");
        assert_eq!(entries.len(), 2);

        delete_entry(&mut entries, "2").unwrap();
        assert_eq!(empty_trash(&mut entries), 1);
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn test_add_entry_not_deleted() {
        let mut entries: Vec<Entry> = vec![];
        add_entry(&mut entries, input("new")).unwrap();
        assert!(!entries[0].deleted);
    }
}
