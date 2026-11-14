//! 业务命令模块

pub mod audit;
mod entry;
mod category;
mod tag;
mod common;
mod collection;
mod generator;
mod totp;
mod clipboard;
mod hibp;
mod validate;
pub mod export;

pub use audit::*;
pub use entry::*;
pub use category::*;
pub use tag::*;
pub use common::*;
pub use collection::*;
pub use generator::*;
pub use totp::*;
pub use clipboard::*;
pub use hibp::*;
pub use validate::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    #[test]
    fn test_generate_password() {
        let options = PasswordOptions {
            length: 20, use_lowercase: true, use_uppercase: true,
            use_digits: true, use_symbols: true, exclude_ambiguous: false,
        };
        let password = generate_password(&options);
        assert_eq!(password.len(), 20);
    }

    #[test]
    fn test_search_entries() {
        let entries = vec![
            Entry {
                id: "1".to_string(), title: "GitHub".to_string(),
                username: "user@example.com".to_string(), password: "pass".to_string(),
                url: "https://github.com".to_string(), note: "".to_string(),
                totp_secret: "".to_string(), category: "开发".to_string(),
                tags: vec![], favorite: false, archived: false,
                deleted: false, deleted_at: None,
                created_at: 0, updated_at: 0,
            },
            Entry {
                id: "2".to_string(), title: "Gmail".to_string(),
                username: "user@gmail.com".to_string(), password: "pass".to_string(),
                url: "https://gmail.com".to_string(), note: "".to_string(),
                totp_secret: "".to_string(), category: "邮箱".to_string(),
                tags: vec![], favorite: false, archived: false,
                deleted: false, deleted_at: None,
                created_at: 0, updated_at: 0,
            },
        ];
        let query = SearchQuery { keyword: "git".to_string(), category: None, include_archived: false };
        let results = search_entries(&entries, &query);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "GitHub");
    }
}
