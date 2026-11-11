<script setup lang="ts">
/**
 * Sidebar 平铺导航（平铺分组）
 *
 * 顶部 logo header（高度同 navbar）：左侧 logo+文字
 * 主体：平铺分组菜单（常显直达，分组标题仅作视觉分隔）
 * 折叠态：仅图标列（title 提示）
 */
import { useRoute, useRouter } from "vue-router";
import { useLayoutStore } from "@/stores/layout";
import SidebarLogo from "./components/SidebarLogo.vue";
import SidebarNav from "./components/SidebarNav.vue";
import SidebarBottom from "./components/SidebarBottom.vue";

const route = useRoute();
const router = useRouter();
const layout = useLayoutStore();

function navigate(key: string) {
  router.push(key);
}
</script>

<template>
  <div class="sidebar shell-panel" :class="{ collapsed: layout.sidebarCollapsed }">
    <SidebarLogo :collapsed="layout.sidebarCollapsed" @home="navigate('/list')" />
    <SidebarNav
      :collapsed="layout.sidebarCollapsed"
      :current-path="route.path"
      @navigate="navigate"
    />
    <SidebarBottom :collapsed="layout.sidebarCollapsed" />
  </div>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  height: 100%;
  transition: width var(--transition-normal);
  overflow: hidden;
  flex-shrink: 0;
  width: var(--sidebar-width-expanded, 200px);
}
.sidebar.collapsed {
  width: var(--sidebar-width, 60px);
}
.sidebar.collapsed .sidebar-logo {
  justify-content: center;
  padding: 0;
}
.sidebar.collapsed .sidebar-bottom {
  justify-content: center;
}
</style>
