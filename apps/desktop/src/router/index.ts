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
  // ===== 工具 =====
  {
    path: "/totp",
    name: "totp",
    component: () => import("@/views/totp/index.vue"),
    meta: { title: "TOTP", group: "工具", fullsize: true },
  },
  {
    path: "/generator",
    name: "generator",
    component: () => import("@/views/generator/index.vue"),
    meta: { title: "密码生成器", fullsize: true },
  },
  // ===== 设置 =====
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
