//! 常用资料管理：手机、邮箱、用户名等常用值的增删改与前缀匹配。

use uuid::Uuid;

use crate::error::{Error, Result};
use crate::model::*;

fn normalize_input(input: CommonFieldInput) -> Result<CommonFieldInput> {
    let kind = input.kind.trim().to_string();
    if !COMMON_FIELD_KINDS.iter().any(|(key, _)| *key == kind) {
        return Err(Error::Vault("不支持的资料类型".to_string()));
    }
    let value = input.value.trim().to_string();
    if value.is_empty() {
        return Err(Error::Vault("资料内容不能为空".to_string()));
    }
    if value.chars().count() > 500 {
        return Err(Error::Vault("资料内容不能超过 500 个字符".to_string()));
    }
    let label = input.label.trim().to_string();
    if label.chars().count() > 50 {
        return Err(Error::Vault("备注不能超过 50 个字符".to_string()));
    }
    Ok(CommonFieldInput { kind, label, value })
}

fn ensure_unique(fields: &[CommonField], input: &CommonFieldInput, exclude_id: Option<&str>) -> Result<()> {
    if fields.iter().any(|f| {
        !f.deleted
            && f.id != exclude_id.unwrap_or("")
            && f.kind == input.kind
            && f.value.eq_ignore_ascii_case(&input.value)
    }) {
        return Err(Error::Vault("该常用资料已存在".to_string()));
    }
    Ok(())
}

pub fn add_common_field(fields: &mut Vec<CommonField>, input: CommonFieldInput) -> Result<String> {
    let input = normalize_input(input)?;
    ensure_unique(fields, &input, None)?;
    let now = chrono::Utc::now().timestamp();
    let id = Uuid::new_v4().to_string();
    fields.push(CommonField {
        id: id.clone(),
        kind: input.kind,
        label: input.label,
        value: input.value,
        deleted: false,
        created_at: now,
        updated_at: now,
    });
    Ok(id)
}

pub fn update_common_field(fields: &mut Vec<CommonField>, id: &str, input: CommonFieldInput) -> Result<()> {
    let input = normalize_input(input)?;
    ensure_unique(fields, &input, Some(id))?;
    let field = fields
        .iter_mut()
        .find(|f| f.id == id && !f.deleted)
        .ok_or_else(|| Error::Vault("常用资料不存在".to_string()))?;
    field.kind = input.kind;
    field.label = input.label;
    field.value = input.value;
    field.updated_at = chrono::Utc::now().timestamp();
    Ok(())
}

/// 软删除：保留墓碑使保存合并能把删除传播到其他客户端
pub fn delete_common_field(fields: &mut Vec<CommonField>, id: &str) -> Result<()> {
    let field = fields
        .iter_mut()
        .find(|f| f.id == id && !f.deleted)
        .ok_or_else(|| Error::Vault("常用资料不存在".to_string()))?;
    field.deleted = true;
    field.updated_at = chrono::Utc::now().timestamp();
    Ok(())
}

/// 未删除的常用资料（按类型顺序、再按最近更新排序）
pub fn list_common_fields(fields: &[CommonField]) -> Vec<CommonField> {
    let kind_order = |kind: &str| {
        COMMON_FIELD_KINDS
            .iter()
            .position(|(key, _)| *key == kind)
            .unwrap_or(COMMON_FIELD_KINDS.len())
    };
    let mut out: Vec<CommonField> = fields.iter().filter(|f| !f.deleted).cloned().collect();
    out.sort_by(|a, b| {
        kind_order(&a.kind)
            .cmp(&kind_order(&b.kind))
            .then_with(|| b.updated_at.cmp(&a.updated_at))
            .then_with(|| a.value.to_lowercase().cmp(&b.value.to_lowercase()))
    });
    out
}

/// 前缀匹配（大小写不敏感）：输入为空返回全部；limit = 0 不限制数量
pub fn match_common_fields_prefix(fields: &[CommonField], prefix: &str, limit: usize) -> Vec<CommonField> {
    let needle = prefix.trim().to_lowercase();
    let mut out: Vec<CommonField> = list_common_fields(fields)
        .into_iter()
        .filter(|f| f.value.to_lowercase().starts_with(&needle))
        .collect();
    if limit > 0 {
        out.truncate(limit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(kind: &str, label: &str, value: &str) -> CommonFieldInput {
        CommonFieldInput { kind: kind.into(), label: label.into(), value: value.into() }
    }

    #[test]
    fn add_update_delete_roundtrip() {
        let mut fields = Vec::new();
        let id = add_common_field(&mut fields, input("email", "个人", "me@example.com")).unwrap();
        assert_eq!(list_common_fields(&fields).len(), 1);

        // 同类型同内容（忽略大小写）拒绝重复
        assert!(add_common_field(&mut fields, input("email", "", "ME@example.com")).is_err());
        // 不同类型允许同内容
        let id2 = add_common_field(&mut fields, input("username", "", "me@example.com")).unwrap();
        assert_ne!(id, id2);

        update_common_field(&mut fields, &id, input("email", "工作", "work@example.com")).unwrap();
        let updated = fields.iter().find(|f| f.id == id).unwrap();
        assert_eq!(updated.value, "work@example.com");
        assert_eq!(updated.label, "工作");

        delete_common_field(&mut fields, &id).unwrap();
        assert_eq!(list_common_fields(&fields).len(), 1);
        assert!(delete_common_field(&mut fields, &id).is_err(), "墓碑不可重复删除");
        // 删除后可重新添加同内容
        add_common_field(&mut fields, input("email", "", "work@example.com")).unwrap();
    }

    #[test]
    fn validation_rejects_bad_input() {
        let mut fields = Vec::new();
        assert!(add_common_field(&mut fields, input("unknown", "", "x")).is_err());
        assert!(add_common_field(&mut fields, input("phone", "", "   ")).is_err());
        let long = "a".repeat(501);
        assert!(add_common_field(&mut fields, input("other", "", &long)).is_err());
        let long_label = "b".repeat(51);
        assert!(add_common_field(&mut fields, input("other", &long_label, "x")).is_err());
    }

    #[test]
    fn prefix_match_is_case_insensitive_and_filtered() {
        let mut fields = Vec::new();
        add_common_field(&mut fields, input("email", "个人", "Me@Example.com")).unwrap();
        add_common_field(&mut fields, input("phone", "工作", "13800138000")).unwrap();
        add_common_field(&mut fields, input("username", "", "meow")).unwrap();
        let phone_id = fields[1].id.clone();
        delete_common_field(&mut fields, &phone_id).unwrap();

        let matched = match_common_fields_prefix(&fields, "me", 0);
        assert_eq!(matched.len(), 2);
        assert!(matched.iter().all(|f| f.value.to_lowercase().starts_with("me")));
        assert_eq!(match_common_fields_prefix(&fields, "me", 1).len(), 1);
        // 已删除的手机号不参与联想；空输入返回全部未删除项
        assert!(match_common_fields_prefix(&fields, "138", 0).is_empty());
        assert_eq!(match_common_fields_prefix(&fields, "", 0).len(), 2);
        assert!(match_common_fields_prefix(&fields, "example", 0).is_empty(), "只做前缀匹配而非包含匹配");
    }
}
