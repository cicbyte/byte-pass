//! 密码健康审计：弱密码 / 重复使用 / HIBP 泄露（批量）
//!
//! 本地分析（audit_entries）为纯函数，瞬时完成；
//! HIBP 批量检查（batch_check_leaks）按去重后的密码逐个查询，
//! 由调用方（桌面端）负责进度反馈与节流。

use crate::error::Result;
use crate::model::Entry;
use serde::Serialize;
use std::collections::HashMap;

/// 审计发现的单个条目
#[derive(Debug, Clone, Serialize)]
pub struct AuditItem {
    pub id: String,
    pub title: String,
    pub username: String,
    /// 问题说明（如"强度：弱"、"出现于 N 次已知泄露"）
    pub detail: String,
}

/// 重复使用组：同一密码被多个条目使用
#[derive(Debug, Clone, Serialize)]
pub struct ReuseGroup {
    pub entries: Vec<AuditItem>,
    /// 使用该密码的条目数
    pub usage: usize,
}

/// 本地审计报告（不含 HIBP 网络检查）
#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    /// 参与审计的条目数（未删除且有密码）
    pub total: usize,
    /// 健康分 0-100（弱密码与重复使用的扣分制）
    pub score: u32,
    pub weak: Vec<AuditItem>,
    pub reused: Vec<ReuseGroup>,
}

fn item(e: &Entry, detail: impl Into<String>) -> AuditItem {
    AuditItem {
        id: e.id.clone(),
        title: e.title.clone(),
        username: e.username.clone(),
        detail: detail.into(),
    }
}

/// 本地审计：弱密码 + 重复使用 + 健康分。
/// 已删除条目与空密码条目不参与（空密码通常是无密码的备注类条目）。
pub fn audit_entries(entries: &[Entry]) -> AuditReport {
    let active: Vec<&Entry> = entries
        .iter()
        .filter(|e| !e.deleted && !e.password.is_empty())
        .collect();

    // 弱密码：复用密码强度评分（仅展示口径，与创建门槛无关）
    let weak: Vec<AuditItem> = active
        .iter()
        .filter(|e| crate::crypto::check_password_strength(&e.password).0 == "弱")
        .map(|e| item(e, "强度：弱"))
        .collect();

    // 重复使用：按密码明文分组（数据本就在内存中，无额外暴露）
    let mut groups: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for e in &active {
        groups.entry(e.password.as_str()).or_default().push(e);
    }
    let mut reused: Vec<ReuseGroup> = groups
        .into_values()
        .filter(|g| g.len() >= 2)
        .map(|g| ReuseGroup {
            usage: g.len(),
            entries: g.iter().map(|e| item(e, format!("与其他 {} 个条目使用相同密码", g.len() - 1))).collect(),
        })
        // 组多的排前面，组内按标题稳定排序
        .collect();
    reused.sort_by(|a, b| b.usage.cmp(&a.usage).then_with(|| {
        a.entries
            .first()
            .map(|i| i.title.as_str())
            .unwrap_or("")
            .cmp(b.entries.first().map(|i| i.title.as_str()).unwrap_or(""))
    }));

    // 健康分：弱密码每个扣 10（上限 60），重复组每个扣 15（上限 40）
    let score = 100u32
        .saturating_sub((weak.len() as u32 * 10).min(60))
        .saturating_sub((reused.len() as u32 * 15).min(40));

    AuditReport {
        total: active.len(),
        score,
        weak,
        reused,
    }
}

/// HIBP 批量检查：对未删除且有密码的条目按密码去重后逐个查询。
///
/// 返回（泄露条目列表, 去重后的密码总数）；网络错误向上传播由调用方决定
/// 中止还是跳过（当前策略：任一查询失败即返回错误，避免给出"未泄露"的误导）。
pub async fn batch_check_leaks(entries: &[Entry]) -> Result<(Vec<AuditItem>, usize)> {
    // password -> 共用该密码的条目（去重减少网络请求，重复密码结果天然一致）
    let mut groups: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for e in entries.iter().filter(|e| !e.deleted && !e.password.is_empty()) {
        groups.entry(e.password.as_str()).or_default().push(e);
    }
    let total = groups.len();

    let mut leaked = Vec::new();
    for (password, entries) in groups {
        let (is_leaked, count) = super::check_password_leaked(password).await?;
        if is_leaked {
            let detail = format!("出现于 {} 次已知泄露", count);
            for e in entries {
                leaked.push(item(e, detail.clone()));
            }
        }
    }
    leaked.sort_by(|a, b| a.title.cmp(&b.title));
    Ok((leaked, total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Entry;

    fn entry(id: &str, title: &str, password: &str, deleted: bool) -> Entry {
        Entry {
            id: id.into(),
            title: title.into(),
            username: String::new(),
            password: password.into(),
            url: String::new(),
            note: String::new(),
            totp_secret: String::new(),
            category: String::new(),
            tags: vec![],
            favorite: false,
            archived: false,
            deleted,
            deleted_at: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn test_weak_and_reuse_detection() {
        let entries = vec![
            entry("1", "强", "Str0ng!Pass#2026", false),
            entry("2", "弱", "123456", false),
            entry("3", "弱2", "abcabc", false),
            entry("4", "重A", "Same!Pass2026", false),
            entry("5", "重B", "Same!Pass2026", false),
            entry("6", "重C", "Same!Pass2026", false),
            // 已删除与空密码不参与
            entry("7", "已删弱", "123", true),
            entry("8", "无密码", "", false),
        ];
        let report = audit_entries(&entries);
        assert_eq!(report.total, 6);
        assert_eq!(report.weak.len(), 2, "123456 与 abcabc 应判弱");
        assert_eq!(report.reused.len(), 1, "仅一组重复");
        assert_eq!(report.reused[0].usage, 3);
        assert_eq!(report.reused[0].entries.len(), 3);
        // 2 弱（-20）+ 1 组重复（-15）= 65
        assert_eq!(report.score, 65);
    }

    #[test]
    fn test_all_healthy_full_score() {
        let entries = vec![entry("1", "a", "G00d!Pass#One", false), entry("2", "b", "G00d!Pass#Two", false)];
        let report = audit_entries(&entries);
        assert_eq!(report.score, 100);
        assert!(report.weak.is_empty());
        assert!(report.reused.is_empty());
    }
}
