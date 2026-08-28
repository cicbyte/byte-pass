<script setup lang="ts">
/**
 * Navbar 自绘标题栏（byte-pass 密码管理器）
 *
 * 左：收缩按钮 + 面包屑
 * 中：保险库切换器
 * 右：锁定 + 明暗切换 + 设置 + 窗口控制
 */
import { ref, computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  MinusOutlined,
  BorderOutlined,
  CloseOutlined,
  SettingOutlined,
  MenuFoldOutlined,
  MenuUnfoldOutlined,
  LockOutlined,
  DownOutlined,
  PlusOutlined,
  CheckOutlined,
  LoadingOutlined,
  PoweroffOutlined,
} from "@ant-design/icons-vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useThemeStore } from "@/stores/theme";
import { useLayoutStore } from "@/stores/layout";
import { useVaultStore } from "@/stores/vault";
import { lockVault, listVaults, unlockVault, getConfig } from "@/api/vault";
import type { VaultEntry } from "@/api/vault";
import { message, Modal } from "ant-design-vue";

const route = useRoute();
const router = useRouter();
const themeStore = useThemeStore();
const layout = useLayoutStore();
const vaultStore = useVaultStore();
const appWindow = getCurrentWindow();

/** 面包屑：分组 / 页名 两级 */
const breadcrumbItems = computed(() => {
  const group = (route.meta.group as string) || "";
  const title = (route.meta.title as string) || "byte-pass";
  const items: { label: string }[] = [];
  if (group) items.push({ label: group });
  items.push({ label: title });
  return items;
});

// ===== 保险库切换弹窗 =====
const popoverVisible = ref(false);
const vaultList = ref<VaultEntry[]>([]);
const switchingVault = ref("");

async function loadVaultList() {
  try {
    vaultList.value = await listVaults();
  } catch (e) {
    console.error("操作失败:", e);
    // ignore
  }
}

function onPopoverOpen(visible: boolean) {
  popoverVisible.value = visible;
  if (visible) {
    loadVaultList();
  }
}

async function switchToVault(entry: VaultEntry) {
  if (entry.name === vaultStore.vaultName) return;
  switchingVault.value = entry.name;
  try {
    // 先锁定当前保险库
    await lockVault();
    vaultStore.lock();
    popoverVisible.value = false;
    // 跳转到解锁页，自动选中目标保险库
    router.push({ path: "/unlock", query: { vault: entry.name } });
  } catch (e) {
    console.error("操作失败:", e);
    vaultStore.lock();
    popoverVisible.value = false;
    router.push({ path: "/unlock", query: { vault: entry.name } });
  } finally {
    switchingVault.value = "";
  }
}

function goCreateVault() {
  popoverVisible.value = false;
  router.push({ path: "/unlock", query: { action: "create" } });
  // 同时锁定
  lockVault().catch(() => {});
  vaultStore.lock();
}

/** 锁定 vault */
async function handleLock() {
  try {
    await lockVault();
    vaultStore.lock();
    message.success("已锁定");
  } catch (e) {
    console.error("操作失败:", e);
    message.error("锁定失败");
  }
}

/** 退出应用（真正退出，不隐藏到托盘） */
async function handleQuit() {
  try {
    const { config } = await getConfig();
    if (config.hide_to_tray) {
      Modal.confirm({
        title: "退出应用",
        content: "确定要完全退出 byte-pass 吗？",
        okText: "退出",
        cancelText: "取消",
        onOk: async () => {
          // 强制关闭，不触发 hide_to_tray 逻辑
          await appWindow.destroy();
        },
      });
    } else {
      await appWindow.close();
    }
  } catch (e) {
    console.error("操作失败:", e);
    await appWindow.close();
  }
}
</script>

<template>
  <div class="navbar" data-tauri-drag-region>
    <div class="navbar-left" data-tauri-drag-region>
      <button
        class="sidebar-toggle"
        data-tauri-drag-region="false"
        :title="layout.sidebarCollapsed ? '展开菜单' : '收起菜单'"
        @click="layout.toggleSidebar()"
      >
        <MenuUnfoldOutlined v-if="layout.sidebarCollapsed" />
        <MenuFoldOutlined v-else />
      </button>

      <a-breadcrumb class="breadcrumb" separator="/" data-tauri-drag-region="false">
        <a-breadcrumb-item
          v-for="(item, idx) in breadcrumbItems"
          :key="idx"
          :class="{ 'crumb-current': idx === breadcrumbItems.length - 1 }"
        >
          {{ item.label }}
        </a-breadcrumb-item>
      </a-breadcrumb>
    </div>

    <div class="navbar-center" data-tauri-drag-region>
      <a-popover
        trigger="click"
        placement="bottom"
        overlay-class-name="vault-switcher-popover"
        :open="popoverVisible"
        @open-change="onPopoverOpen"
      >
        <template #content>
          <div class="vault-popover">
            <div class="vault-popover-head">
              <span class="vault-popover-title">切换保险库</span>
              <span v-if="vaultList.length" class="vault-popover-count">{{ vaultList.length }} 个</span>
            </div>
            <div class="vault-popover-list">
              <div
                v-for="entry in vaultList"
                :key="entry.name"
                class="vault-popover-item"
                :class="{ active: entry.name === vaultStore.vaultName, switching: switchingVault === entry.name }"
                @click="switchToVault(entry)"
              >
                <div class="vault-popover-item-icon">
                  <LockOutlined />
                </div>
                <div class="vault-popover-item-info">
                  <span class="vault-popover-item-name">{{ entry.name }}</span>
                  <span v-if="entry.hint" class="vault-popover-item-hint">{{ entry.hint }}</span>
                </div>
                <CheckOutlined v-if="entry.name === vaultStore.vaultName" class="vault-popover-check" />
                <LoadingOutlined v-else-if="switchingVault === entry.name" class="vault-popover-loading" />
              </div>
            </div>
            <div class="vault-popover-action" @click="goCreateVault">
              <PlusOutlined class="vault-popover-action-icon" />
              <span>新建保险库</span>
            </div>
          </div>
        </template>
        <span
          v-if="vaultStore.vaultName"
          class="vault-badge"
          :class="{ open: popoverVisible }"
          data-tauri-drag-region="false"
        >
          <LockOutlined class="vault-badge-icon" />
          {{ vaultStore.vaultName }}
          <DownOutlined class="vault-badge-arrow" />
        </span>
      </a-popover>
    </div>

    <div class="navbar-right" data-tauri-drag-region>
      <button class="icon-btn" title="锁定" @click="handleLock">
        <LockOutlined />
      </button>
      <button class="icon-btn" title="退出应用" @click="handleQuit">
        <PoweroffOutlined />
      </button>
      <button
        class="icon-btn"
        :title="themeStore.isDark ? '切换到浅色' : '切换到深色'"
        @click="themeStore.setMode(themeStore.isDark ? 'light' : 'dark')"
      >
        <svg v-if="themeStore.isDark" class="theme-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <circle cx="12" cy="12" r="5" />
          <line x1="12" y1="1" x2="12" y2="3" />
          <line x1="12" y1="21" x2="12" y2="23" />
          <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
          <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
          <line x1="1" y1="12" x2="3" y2="12" />
          <line x1="21" y1="12" x2="23" y2="12" />
          <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
          <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
        </svg>
        <svg v-else class="theme-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
        </svg>
      </button>
      <button class="icon-btn" title="设置" @click="router.push('/settings')">
        <SettingOutlined />
      </button>
      <span class="divider" />
      <button class="win-btn" title="最小化" @click="appWindow.minimize()">
        <MinusOutlined />
      </button>
      <button class="win-btn" title="最大化" @click="appWindow.toggleMaximize()">
        <BorderOutlined />
      </button>
      <button class="win-btn win-close" title="关闭" @click="appWindow.close()">
        <CloseOutlined />
      </button>
    </div>
  </div>
</template>

<style scoped>
.navbar {
  height: var(--navbar-height);
  display: flex;
  align-items: center;
  padding: 0 var(--spacing-md);
  border-bottom: 1px solid var(--border-frame);
  background: var(--bg-header);
  flex-shrink: 0;
  user-select: none;
}
.navbar-left {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  min-width: 120px;
}
.sidebar-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  border-radius: var(--radius-xs);
  cursor: pointer;
  transition: all var(--transition-fast);
  flex-shrink: 0;
  font-size: 15px;
}
.sidebar-toggle:hover {
  background: var(--bg-elevated);
  color: var(--color-primary);
}
.navbar-center {
  flex: 1;
  display: flex;
  justify-content: center;
  padding: 0 var(--spacing-md);
}
.vault-badge {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 28px;
  padding: 0 12px;
  /* 透明背景与顶栏融为一体，避免"输入框"观感 */
  background: transparent;
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
  cursor: pointer;
  transition: all var(--transition-fast);
  user-select: none;
}
.vault-badge:hover,
.vault-badge.open {
  background: var(--bg-elevated);
  border-color: var(--color-primary);
  color: var(--color-primary);
}
.vault-badge-icon {
  font-size: 12px;
  color: var(--color-primary);
}
.vault-badge-arrow {
  font-size: 10px;
  opacity: 0.45;
  transition: transform 0.2s ease, opacity var(--transition-fast);
}
.vault-badge:hover .vault-badge-arrow,
.vault-badge.open .vault-badge-arrow {
  opacity: 1;
}
.vault-badge.open .vault-badge-arrow {
  transform: rotate(180deg);
}
.navbar-right {
  display: flex;
  align-items: center;
  gap: 2px;
  min-width: 120px;
  justify-content: flex-end;
}
.breadcrumb {
  font-size: 13px;
  color: var(--text-secondary);
}
.breadcrumb :deep(.ant-breadcrumb-link) {
  color: var(--text-tertiary);
}
.breadcrumb :deep(.ant-breadcrumb-separator) {
  color: var(--text-disabled);
}
.breadcrumb :deep(.crumb-current > .ant-breadcrumb-link) {
  color: var(--color-primary);
  font-weight: 600;
}
.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 15px;
  transition: all var(--transition-fast);
}
.theme-icon {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}
.icon-btn:hover {
  background: var(--bg-elevated);
  color: var(--text-primary);
}
.divider {
  width: 1px;
  height: 18px;
  background: var(--border-base);
  margin: 0 4px;
}
.win-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 28px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: var(--radius-xs);
  font-size: 13px;
  transition: all var(--transition-fast);
}
.win-btn:hover {
  background: var(--bg-elevated);
  color: var(--text-primary);
}
.win-close:hover {
  background: var(--color-danger);
  color: #fff;
}

/* ===== 保险库切换下拉 ===== */
/* 弹层内边距由全局样式 .vault-switcher-popover 置零，这里只负责自身布局 */
.vault-popover {
  width: 264px;
  padding: 6px;
}
.vault-popover-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 8px 4px;
}
.vault-popover-title {
  font-size: 11px;
  font-weight: 600;
  color: var(--text-tertiary);
  letter-spacing: 0.5px;
}
.vault-popover-count {
  font-size: 11px;
  color: var(--text-tertiary);
  opacity: 0.7;
}
.vault-popover-list {
  max-height: 268px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 2px 0;
}
.vault-popover-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px 8px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  transition: background var(--transition-fast);
}
.vault-popover-item:hover {
  background: var(--bg-elevated);
}
.vault-popover-item.active {
  background: var(--color-primary-bg);
}
.vault-popover-item.switching {
  opacity: 0.55;
  pointer-events: none;
}
.vault-popover-item-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border-radius: var(--radius-sm);
  background: var(--bg-elevated);
  color: var(--text-tertiary);
  font-size: 12px;
  flex-shrink: 0;
}
.vault-popover-item.active .vault-popover-item-icon {
  background: var(--color-primary);
  color: #fff;
}
.vault-popover-item-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.vault-popover-item-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.vault-popover-item.active .vault-popover-item-name {
  color: var(--color-primary);
  font-weight: 600;
}
.vault-popover-item-hint {
  font-size: 11px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.vault-popover-check {
  font-size: 12px;
  color: var(--color-primary);
  flex-shrink: 0;
}
.vault-popover-loading {
  font-size: 13px;
  color: var(--color-primary);
  flex-shrink: 0;
}
/* 底部操作行：负边距抵消 .vault-popover 自身 padding，贴底撑满宽度 */
.vault-popover-action {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 4px -6px -6px;
  padding: 9px 14px;
  border-top: 1px solid var(--border-light);
  font-size: 13px;
  font-weight: 500;
  color: var(--color-primary);
  cursor: pointer;
  transition: background var(--transition-fast);
}
.vault-popover-action:hover {
  background: var(--color-primary-bg);
}
.vault-popover-action-icon {
  font-size: 12px;
}
</style>

<style>
/*
 * 弹层内容会被传送到 body 下，scoped 样式作用不到 antd 内层，
 * 需全局按 overlay 类名清零默认内边距，交给 .vault-popover 自行控制留白。
 */
.vault-switcher-popover .ant-popover-inner,
.vault-switcher-popover .ant-popover-inner-content {
  padding: 0;
  border-radius: 10px;
}
</style>
