import { createRouter, createWebHashHistory } from "vue-router";

const routes = [
  {
    path: "/",
    name: "dashboard",
    component: () => import("@/views/dashboard/index.vue"),
    meta: { title: "仪表盘", fullsize: true },
  },
  // ===== 文章 =====
  {
    path: "/articles",
    name: "articles",
    component: () => import("@/views/articles/index.vue"),
    meta: { title: "文章", fullsize: true },
  },
  {
    path: "/articles/new",
    name: "article-new",
    component: () => import("@/views/articles/Editor.vue"),
    meta: { title: "新建文章", fullsize: true },
  },
  {
    path: "/articles/:id",
    name: "article-edit",
    component: () => import("@/views/articles/Editor.vue"),
    meta: { title: "编辑文章", fullsize: true },
  },
  // ===== 管理 =====
  {
    path: "/categories",
    name: "categories",
    component: () => import("@/views/categories/index.vue"),
    meta: { title: "分类", fullsize: true },
  },
  {
    path: "/tags",
    name: "tags",
    component: () => import("@/views/tags/index.vue"),
    meta: { title: "标签", fullsize: true },
  },
  {
    path: "/media",
    name: "media",
    component: () => import("@/views/media/index.vue"),
    meta: { title: "媒体", fullsize: true },
  },
  // ===== 系统 =====
  {
    path: "/docs",
    name: "docs",
    component: () => import("@/views/docs/index.vue"),
    meta: { title: "文档", fullsize: true },
  },
  {
    path: "/settings",
    name: "settings",
    component: () => import("@/views/settings/index.vue"),
    meta: { title: "设置", fullsize: true },
  },
];

const router = createRouter({
  history: createWebHashHistory(),
  routes,
});

export default router;
