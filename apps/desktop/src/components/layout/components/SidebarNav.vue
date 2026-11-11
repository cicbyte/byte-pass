<script setup lang="ts">
/**
 * Sidebar 主体导航（平铺分组）
 *
 * 全部菜单项常显直达：小标题仅作视觉分隔，不折叠——
 * 分组折叠只增加点击成本且收起时当前路由高亮不可见。
 *
 * 折叠态：所有项合并为居中图标列，label 通过 title 提示。
 */
import {
  menuGroups,
  topItems,
  labelOf,
} from "../lib/constants";

defineProps<{
  collapsed: boolean;
  currentPath: string;
}>();

const emit = defineEmits<{
  (e: "navigate", key: string): void;
}>();
</script>

<template>
  <nav class="sidebar-nav" :class="{ collapsed }">
    <!-- 顶层独立项 -->
    <div
      v-for="item in topItems"
      :key="item.key"
      class="nav-item top-item"
      :class="{ active: currentPath === item.key }"
      :title="collapsed ? labelOf[item.key] : undefined"
      @click="emit('navigate', item.key)"
    >
      <component :is="item.icon" class="nav-icon" />
      <span v-if="!collapsed" class="nav-label">{{ labelOf[item.key] }}</span>
    </div>

    <!-- 分组（标题为静态文字，不可点击不折叠） -->
    <template v-for="group in menuGroups" :key="group.key">
      <div v-if="!collapsed" class="nav-label-title">{{ group.label }}</div>
      <div
        v-for="child in group.children"
        :key="child.key"
        class="nav-item"
        :class="{ active: currentPath === child.key }"
        :title="collapsed ? labelOf[child.key] : undefined"
        @click="emit('navigate', child.key)"
      >
        <component :is="child.icon" class="nav-icon" />
        <span v-if="!collapsed" class="nav-label">{{ labelOf[child.key] }}</span>
      </div>
    </template>
  </nav>
</template>

<style scoped>
/* ===== 平铺导航 ===== */
.sidebar-nav {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-sm);
  display: flex;
  flex-direction: column;
}

.sidebar-nav.collapsed {
  justify-content: flex-start;
  align-items: center;
  padding: 10px;
}

.sidebar-nav::-webkit-scrollbar {
  width: 5px;
}
.sidebar-nav::-webkit-scrollbar-thumb {
  background: var(--border-base);
  border-radius: 3px;
}

/* 分组标题：静态文字分隔，不可点击（仪器标签：小号 + 宽字距） */
.nav-label-title {
  font-size: 10.5px;
  font-weight: 600;
  color: var(--text-tertiary);
  letter-spacing: 0.12em;
  padding: 14px 10px 4px;
  user-select: none;
  white-space: nowrap;
}
/* 第一个分组标题紧跟 top items，减少上边距 */
.nav-label-title:first-of-type {
  padding-top: 6px;
}
.collapsed .nav-label-title {
  display: none;
}

/* 菜单项：30px 药丸 */
.nav-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  height: 30px;
  padding: 0 8px;
  margin-bottom: 2px;
  border-radius: 8px;
  cursor: pointer;
  transition: color 120ms ease, background 120ms ease;
  color: var(--text-secondary);
  font-size: 13px;
  white-space: nowrap;
  flex-shrink: 0;
  width: 100%;
}
.nav-item:hover {
  background: var(--color-nav-hover, rgba(128, 128, 128, 0.08));
  color: var(--text-primary);
}
.nav-item:hover .nav-icon {
  color: var(--text-primary);
}
/* 选中态：主色 tint 底 + 左侧主色竖线 + 图标光晕（仪器面板语言） */
.nav-item.active {
  background: var(--color-nav-active, rgba(128, 128, 128, 0.14));
  font-weight: 550;
  color: var(--color-primary);
  box-shadow: inset 2px 0 0 var(--color-primary);
}
.nav-item.active .nav-icon {
  color: var(--color-primary);
  filter: drop-shadow(0 0 5px var(--color-primary-border, transparent));
}

/* 顶层独立项：视觉更重 */
.nav-item.top-item {
  padding: 0 9px;
  font-weight: 500;
}

/* 折叠态：居中图标列 */
.collapsed .nav-item {
  justify-content: center;
  padding: 0;
  width: 38px;
  height: 38px;
  border-radius: 10px;
}

.nav-icon {
  font-size: 15px;
  flex-shrink: 0;
  color: var(--text-tertiary);
  transition: color 120ms ease;
}
.nav-item.active .nav-icon {
  color: var(--color-primary);
}

.nav-label {
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
