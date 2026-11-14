//! screens —— 各路由页面。

pub mod audit;
pub mod common_fields;
pub mod docs;
pub mod entry_form;
pub mod flag_list;
pub mod generator;
pub mod list;
pub mod meta_manager;
pub mod settings;
pub mod settings_appearance;
pub mod settings_common;
pub mod totp;
pub mod trash;
pub mod unlock;

pub use audit::AuditScreen;
pub use common_fields::CommonFieldsScreen;
pub use docs::DocsScreen;
pub use flag_list::{FlagKind, FlagListScreen};
pub use list::ListScreen;
pub use meta_manager::{MetaKind, MetaManagerScreen};
pub use settings::SettingsScreen;
pub use trash::TrashScreen;
pub use unlock::UnlockScreen;
