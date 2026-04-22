/**
 * 侧边栏静态菜单数据（byte-pass 密码管理器导航结构）
 *
 * 顶层独立项 topItems + 分组菜单 menuGroups。key 即路由 path，
 * icon 为 ant-design 图标组件。labelOf 提供 key→中文标签，
 * groupOf 由 path 反查所属分组（用于折叠态高亮）。
 *
 * 导航：密码列表 ｜ 工具（密码生成器） ｜ 系统（设置）
 */
import type { Component } from "vue";
import {
  LockOutlined,
  KeyOutlined,
  SettingOutlined,
  DatabaseOutlined,
  TagsOutlined,
  StarOutlined,
  InboxOutlined,
  SafetyOutlined,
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

/** 顶层独立项（不属任何分组，展开态常驻顶部） */
export const topItems: MenuItem[] = [];

/** 分组菜单 */
export const menuGroups: MenuGroup[] = [
  {
    key: "passwords",
    label: "密码",
    icon: LockOutlined,
    children: [
      { key: "/list", icon: LockOutlined },
      { key: "/favorites", icon: StarOutlined },
      { key: "/archive", icon: InboxOutlined },
      { key: "/totp", icon: SafetyOutlined },
    ],
  },
  {
    key: "basic",
    label: "基础数据",
    icon: DatabaseOutlined,
    children: [
      { key: "/categories", icon: DatabaseOutlined },
      { key: "/tags", icon: TagsOutlined },
    ],
  },
  {
    key: "tools",
    label: "工具",
    icon: KeyOutlined,
    children: [
      { key: "/generator", icon: KeyOutlined },
    ],
  },
  {
    key: "system",
    label: "系统",
    icon: SettingOutlined,
    children: [
      { key: "/settings", icon: SettingOutlined },
    ],
  },
];

/** key → 中文标签（顶层项 + 所有分组子项） */
export const labelOf: Record<string, string> = {
  "/list": "密码",
  "/favorites": "收藏夹",
  "/archive": "归档",
  "/categories": "分类管理",
  "/tags": "标签管理",
  "/totp": "TOTP 验证码",
  "/generator": "密码生成器",
  "/settings": "设置",
};

/** 由当前 path 反查所属分组 key（无匹配返回 undefined） */
export function groupOf(path: string): string | undefined {
  for (const g of menuGroups) {
    if (g.children.some((c) => c.key === path)) return g.key;
  }
  return undefined;
}
