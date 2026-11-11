import { createRouter, createWebHashHistory } from "vue-router";
import { useVaultStore } from "@/stores/vault";

const routes = [
  {
    path: "/",
    redirect: "/unlock",
  },
  // ===== 解锁页 =====
  {
    path: "/unlock",
    name: "unlock",
    component: () => import("@/views/unlock/index.vue"),
    meta: { title: "解锁", fullsize: true },
  },
  // ===== 主界面 =====
  {
    path: "/list",
    name: "list",
    component: () => import("@/views/list/index.vue"),
    meta: { title: "密码", group: "密码", fullsize: true },
  },
  {
    path: "/favorites",
    name: "favorites",
    component: () => import("@/views/favorites/index.vue"),
    meta: { title: "收藏夹", group: "密码", fullsize: true },
  },
  {
    path: "/archive",
    name: "archive",
    component: () => import("@/views/archive/index.vue"),
    meta: { title: "归档", group: "密码", fullsize: true },
  },
  // ===== 基础数据 =====
  {
    path: "/categories",
    name: "categories",
    component: () => import("@/views/categories/index.vue"),
    meta: { title: "分类管理", group: "基础数据", fullsize: true },
  },
  {
    path: "/tags",
    name: "tags",
    component: () => import("@/views/tags/index.vue"),
    meta: { title: "标签管理", group: "基础数据", fullsize: true },
  },
  // ===== 工具箱（密码组下的单页面，工具以弹框打开） =====
  {
    path: "/audit",
    name: "audit",
    component: () => import("@/views/audit/index.vue"),
    meta: { title: "健康审计", group: "密码", fullsize: true },
  },
  {
    path: "/trash",
    name: "trash",
    component: () => import("@/views/trash/index.vue"),
    meta: { title: "回收站", group: "密码", fullsize: true },
  },
  {
    path: "/tools",
    name: "tools",
    component: () => import("@/views/tools/index.vue"),
    meta: { title: "工具箱", group: "密码", fullsize: true },
  },
  // ===== 文档与设置 =====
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

// 路由守卫：未解锁时重定向到 /unlock
router.beforeEach((to) => {
  const vaultStore = useVaultStore();
  if (to.path !== "/unlock" && !vaultStore.isUnlocked) {
    return "/unlock";
  }
  return true;
});

export default router;
