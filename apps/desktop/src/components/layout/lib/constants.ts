/**
 * 侧边栏静态菜单数据（byte-pass 密码管理器导航结构）
 *
 * 全部菜单项常显直达，小标题仅作视觉分隔，不折叠——
 * 分组折叠只增加点击成本且收起时当前路由高亮不可见。
 *
 * 导航：密码列表/健康审计（独立项） ｜ 管理 ｜ 数据 ｜ 系统
 */
import type { Component } from "vue";
import {
  LockOutlined,
  SettingOutlined,
  TagsOutlined,
  StarOutlined,
  InboxOutlined,
  AuditOutlined,
  DeleteOutlined,
  ToolOutlined,
  ClusterOutlined,
  FileTextOutlined,
} from "@ant-design/icons-vue";

export interface MenuItem {
  /** 路由 path（同时作为导航项唯一标识） */
  key: string;
  icon: Component;
}

export interface MenuGroup {
  key: string;
  label: string;
  icon: Component;
  children: MenuItem[];
}

/** 顶层独立项（常驻顶部，视觉更重，相当于快捷入口） */
export const topItems: MenuItem[] = [
  { key: "/list", icon: LockOutlined },
  { key: "/audit", icon: AuditOutlined },
];

/** 分组菜单（分组标题为静态文字标签，不可点击不折叠） */
export const menuGroups: MenuGroup[] = [
  {
    key: "organize",
    label: "管理",
    icon: StarOutlined,
    children: [
      { key: "/favorites", icon: StarOutlined },
      { key: "/archive", icon: InboxOutlined },
      { key: "/trash", icon: DeleteOutlined },
      { key: "/tools", icon: ToolOutlined },
    ],
  },
  {
    key: "data",
    label: "数据",
    icon: ClusterOutlined,
    children: [
      { key: "/categories", icon: ClusterOutlined },
      { key: "/tags", icon: TagsOutlined },
    ],
  },
  {
    key: "system",
    label: "系统",
    icon: SettingOutlined,
    children: [
      { key: "/docs", icon: FileTextOutlined },
      { key: "/settings", icon: SettingOutlined },
    ],
  },
];

/** key → 中文标签（顶层项 + 所有分组子项） */
export const labelOf: Record<string, string> = {
  "/list": "密码列表",
  "/audit": "健康审计",
  "/favorites": "收藏夹",
  "/archive": "归档",
  "/trash": "回收站",
  "/tools": "工具箱",
  "/categories": "分类管理",
  "/tags": "标签管理",
  "/docs": "文档",
  "/settings": "设置",
};

/** 由当前 path 反查所属分组 key（无匹配返回 undefined） */
export function groupOf(path: string): string | undefined {
  if (topItems.some((t) => t.key === path)) return undefined;
  for (const g of menuGroups) {
    if (g.children.some((c) => c.key === path)) return g.key;
  }
  return undefined;
}
