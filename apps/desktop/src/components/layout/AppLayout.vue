<script setup lang="ts">
/**
 * 应用布局（canvas + 浮动圆角面板）
 *
 * 页面背景（--bg-base）作为画布，三个面板（侧栏/导航/内容）
 * 以浮动卡片形式浮在画布上，面板间留 8px 呼吸缝隙。
 *
 * app-layout (flex ROW, gap 8px, padding 8px 10px 10px, bg canvas)
 *   ├── Sidebar.vue (shell-panel)   浮动侧栏面板
 *   └── .app-right (flex COLUMN, gap 8px, flex:1)
 *       ├── Navbar.vue (shell-panel)  45px
 *       └── .app-content (shell-panel) 内容区
 */
import { onMounted, ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { useLayoutStore } from "@/stores/layout";
import { useThemeStore } from "@/stores/theme";
import Navbar from "./Navbar.vue";
import Sidebar from "./Sidebar.vue";
import MainContent from "./MainContent.vue";

const layout = useLayoutStore();
const themeStore = useThemeStore();

/** 保存失败横幅 */
const saveError = ref("");
onMounted(() => {
  listen<{ ok: boolean; error?: string }>("save:status", (event) => {
    if (event.payload && event.payload.ok === false) {
      saveError.value = event.payload.error || "未知错误";
    } else {
      saveError.value = "";
    }
  });
});
</script>

<template>
  <div class="app-layout">
    <Sidebar class="shell-panel" />
    <div class="app-right">
      <Navbar class="shell-panel" />
      <div class="app-content shell-panel">
        <div v-if="saveError" class="save-error-banner" role="alert">
          ⚠ 保存失败：{{ saveError }} —— 改动暂存于内存，锁定或退出后将丢失。
        </div>
        <MainContent />
      </div>
    </div>
  </div>
</template>

<style scoped>
.app-layout {
  display: flex;
  height: 100vh;
  width: 100vw;
  overflow: hidden;
  /* 画布：顶部中心微亮的深空渐晕（浅色为顶部柔光），替代纯平色 */
  background: radial-gradient(
    1200px 760px at 50% -12%,
    color-mix(in srgb, var(--bg-base) 86%, #ffffff 14%),
    var(--bg-base) 62%
  );
  color: var(--text-primary);
  gap: 8px;
  padding: 8px 10px 10px;
}

/* 浮动圆角面板（shell-panel）——背景/边框/阴影统一由此类提供 */
.shell-panel {
  background: var(--bg-surface);
  border: 1px solid var(--border-panel, var(--border-light));
  border-radius: var(--radius-panel, 14px);
  box-shadow: var(--shadow-panel, 0 1px 2px rgba(28,29,33,0.03), 0 8px 24px -16px rgba(28,29,33,0.08));
  overflow: hidden;
  transition: box-shadow 0.35s ease;
}
.shell-panel:hover {
  box-shadow: var(--shadow-panel-hover, 0 1px 3px rgba(28,29,33,0.05), 0 12px 32px -14px rgba(28,29,33,0.12));
}

.app-right {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
  min-height: 0;
}

.app-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  position: relative;
}

.save-error-banner {
  flex-shrink: 0;
  padding: 8px var(--spacing-lg);
  background: var(--color-danger);
  color: #fff;
  font-size: 13px;
  line-height: 1.5;
  user-select: text;
}
</style>
