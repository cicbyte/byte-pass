/**
 * 侧边栏静态菜单数据（ByteLog Desktop 导航结构）
 *
 * 顶层独立项 topItems + 分组菜单 menuGroups。key 即路由 path，
 * icon 为 ant-design 图标组件。labelOf 提供 key→中文标签，
 * groupOf 由 path 反查所属分组（用于折叠态高亮）。
 *
 * 导航：仪表盘 / 文章 ｜ 管理（分类 / 标签 / 媒体） ｜ 系统（文档 / 设置）
 */
import type { Component } from "vue";
import {
  DashboardOutlined,
  FileTextOutlined,
  ClusterOutlined,
  TagsOutlined,
  PictureOutlined,
  SettingOutlined,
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
export const topItems: MenuItem[] = [
  { key: "/", icon: DashboardOutlined },
  { key: "/articles", icon: FileTextOutlined },
];

/** 分组菜单 */
export const menuGroups: MenuGroup[] = [
  {
    key: "manage",
    label: "管理",
    icon: ClusterOutlined,
    children: [
      { key: "/categories", icon: ClusterOutlined },
      { key: "/tags", icon: TagsOutlined },
      { key: "/media", icon: PictureOutlined },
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
  "/": "仪表盘",
  "/articles": "文章",
  "/categories": "分类",
  "/tags": "标签",
  "/media": "媒体",
  "/docs": "文档",
  "/settings": "设置",
};

/** 由当前 path 反查所属分组 key（无匹配返回 undefined） */
export function groupOf(path: string): string | undefined {
  for (const g of menuGroups) {
    if (g.children.some((c) => c.key === path)) return g.key;
  }
  return undefined;
}
