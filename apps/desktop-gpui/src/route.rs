//! route —— 路由表与侧栏菜单数据（对齐 desktop 的 router/index.ts 与 layout/lib/constants.ts）。

use gpui_kit::assets::IconName;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Route {
    /// 解锁页（全屏，无侧栏）
    Unlock,
    List,
    Favorites,
    Archive,
    Audit,
    Tools,
    Trash,
    Categories,
    Tags,
    Common,
    Docs,
    Settings,
}

pub struct NavItem {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: IconName,
}

/// 顶层独立项（常驻顶部，视觉更重，相当于快捷入口）
pub const TOP_ITEMS: [NavItem; 2] = [
    NavItem { key: "/list", label: "密码列表", icon: IconName::KeyRound },
    NavItem { key: "/audit", label: "健康审计", icon: IconName::ShieldCheck },
];

/// 平铺分组菜单（小标题仅视觉分隔，子项常显直达）
pub const GROUPS: [(&str, &[NavItem]); 3] = [
    (
        "管理",
        &[
            NavItem { key: "/favorites", label: "收藏夹", icon: IconName::Star },
            NavItem { key: "/archive", label: "归档", icon: IconName::Inbox },
            NavItem { key: "/trash", label: "回收站", icon: IconName::Trash },
            NavItem { key: "/tools", label: "工具箱", icon: IconName::Wrench },
        ],
    ),
    (
        "数据",
        &[
            NavItem { key: "/categories", label: "分类管理", icon: IconName::FolderTree },
            NavItem { key: "/tags", label: "标签管理", icon: IconName::Tags },
            NavItem { key: "/common", label: "常用资料", icon: IconName::IdCard },
        ],
    ),
    (
        "系统",
        &[
            NavItem { key: "/docs", label: "文档", icon: IconName::FileText },
            NavItem { key: "/settings", label: "设置", icon: IconName::Settings },
        ],
    ),
];

/// 全部侧栏项（顶层 + 各组），用于统一计算悬停下标
pub fn all_items() -> Vec<(&'static str, &'static str, IconName)> {
    let mut v: Vec<(&'static str, &'static str, IconName)> = TOP_ITEMS
        .iter()
        .map(|i| (i.key, i.label, i.icon))
        .collect();
    for (_, items) in GROUPS {
        v.extend(items.iter().map(|i| (i.key, i.label, i.icon)));
    }
    v
}

/// 面包屑：`(上级分组, 当前页名)`
pub type Meta = (Option<&'static str>, &'static str);

impl Route {
    /// 侧栏 key → 路由
    pub fn for_key(key: &str) -> Self {
        match key {
            "/list" => Route::List,
            "/audit" => Route::Audit,
            "/favorites" => Route::Favorites,
            "/archive" => Route::Archive,
            "/trash" => Route::Trash,
            "/tools" => Route::Tools,
            "/categories" => Route::Categories,
            "/tags" => Route::Tags,
            "/common" => Route::Common,
            "/docs" => Route::Docs,
            "/settings" => Route::Settings,
            _ => Route::List,
        }
    }

    /// 路由元信息（router meta.title / meta.group）
    pub fn meta(&self) -> Meta {
        match self {
            Route::Unlock => (None, "解锁"),
            Route::List => (None, "密码列表"),
            Route::Audit => (None, "健康审计"),
            Route::Favorites => (Some("管理"), "收藏夹"),
            Route::Archive => (Some("管理"), "归档"),
            Route::Trash => (Some("管理"), "回收站"),
            Route::Tools => (Some("管理"), "工具箱"),
            Route::Categories => (Some("数据"), "分类管理"),
            Route::Tags => (Some("数据"), "标签管理"),
            Route::Common => (Some("数据"), "常用资料"),
            Route::Docs => (Some("系统"), "文档"),
            Route::Settings => (Some("系统"), "设置"),
        }
    }

    /// 侧栏高亮 key
    pub fn nav_key(&self) -> &'static str {
        match self {
            Route::List | Route::Unlock => "/list",
            Route::Audit => "/audit",
            Route::Favorites => "/favorites",
            Route::Archive => "/archive",
            Route::Trash => "/trash",
            Route::Tools => "/tools",
            Route::Categories => "/categories",
            Route::Tags => "/tags",
            Route::Common => "/common",
            Route::Docs => "/docs",
            Route::Settings => "/settings",
        }
    }

    /// 专注模式（解锁页）：隐藏侧栏与导航
    pub fn is_focus(&self) -> bool {
        matches!(self, Route::Unlock)
    }
}
