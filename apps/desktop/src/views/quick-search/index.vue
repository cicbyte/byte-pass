<script setup lang="ts">
/**
 * 快速搜索窗口
 *
 * 全局快捷键 Alt+Space 呼出，支持：
 * - 模糊搜索条目名称、用户名、URL
 * - 键盘快捷操作：↑↓选择，Enter复制密码，Ctrl+U复制用户名，Ctrl+T复制TOTP
 * - Esc关闭窗口
 */
import { ref, onMounted, onUnmounted, nextTick, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import {
  SearchOutlined,
  UserOutlined,
  KeyOutlined,
  LinkOutlined,
  ClockCircleOutlined,
  CopyOutlined,
  GlobalOutlined,
  LockOutlined,
} from "@ant-design/icons-vue";
import { message } from "ant-design-vue";
import type { Entry } from "@/api/vault";

const searchQuery = ref("");
const searchResults = ref<Entry[]>([]);
const selectedIndex = ref(0);
const loading = ref(false);
const isLocked = ref(false);
const searchInput = ref<HTMLInputElement | null>(null);
const resultList = ref<HTMLElement | null>(null);

const appWindow = getCurrentWindow();

// 检查保险库是否已锁定
async function checkLockStatus() {
  try {
    const locked: boolean = await invoke("is_vault_locked");
    isLocked.value = locked;
  } catch (e) {
    console.error("操作失败:", e);
    isLocked.value = true;
  }
}

// 监听窗口显示事件，重置状态并检查锁定状态
const unlisten = listen("quick-search:show", () => {
  searchQuery.value = "";
  searchResults.value = [];
  selectedIndex.value = 0;
  isLocked.value = false;
  checkLockStatus().then(() => {
    // 锁定状态下不自动聚焦输入框
    if (!isLocked.value) {
      nextTick(() => {
        searchInput.value?.focus();
      });
    }
  });
});

onUnmounted(() => {
  unlisten.then((fn) => fn());
  unlistenLock.then((fn) => fn());
  if (lockPollTimer) clearInterval(lockPollTimer);
});

// 锁定联动：清除明文搜索结果并隐藏窗口
function onLocked() {
  searchQuery.value = "";
  searchResults.value = [];
  isLocked.value = true;
  appWindow.hide();
}
const unlistenLock = listen("vault:locked", onLocked);

// 兜底轮询：主窗口隐藏到托盘时前端定时器可能被节流，
// 宏（lock_vault!）触发的自动锁定不会广播事件，这里定期检查
let lockPollTimer: ReturnType<typeof setInterval> | null = setInterval(async () => {
  try {
    const locked: boolean = await invoke("is_vault_locked");
    if (locked && !isLocked.value) onLocked();
  } catch {
    // ignore
  }
}, 5000);

// 搜索条目
let searchTimer: ReturnType<typeof setTimeout> | null = null;
watch(searchQuery, () => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    performSearch();
  }, 150);
});

async function performSearch() {
  if (!searchQuery.value.trim()) {
    searchResults.value = [];
    return;
  }

  loading.value = true;
  try {
    const res: any = await invoke("get_entries", {
      search: searchQuery.value.trim(),
      category: null,
    });
    // 修复：使用 success 字段判断，检查 error 是否包含锁定信息
    if (!res.success && res.error?.includes("锁定")) {
      isLocked.value = true;
      searchResults.value = [];
    } else if (res.success) {
      isLocked.value = false;
      searchResults.value = res.data || [];
    } else {
      searchResults.value = [];
    }
    selectedIndex.value = 0;
  } catch (e: any) {
    console.error("搜索失败:", e);
    if (e.toString().includes("locked") || e.toString().includes("锁定")) {
      isLocked.value = true;
    }
    searchResults.value = [];
  } finally {
    loading.value = false;
  }
}

// 键盘事件处理
function handleKeydown(e: KeyboardEvent) {
  switch (e.key) {
    case "ArrowDown":
      e.preventDefault();
      if (searchResults.value.length > 0) {
        selectedIndex.value = (selectedIndex.value + 1) % searchResults.value.length;
        scrollToSelected();
      }
      break;

    case "ArrowUp":
      e.preventDefault();
      if (searchResults.value.length > 0) {
        selectedIndex.value =
          (selectedIndex.value - 1 + searchResults.value.length) % searchResults.value.length;
        scrollToSelected();
      }
      break;

    case "Enter":
      e.preventDefault();
      if (searchResults.value.length > 0) {
        if (e.ctrlKey || e.metaKey) {
          // Ctrl+Enter: 打开 URL
          openUrl();
        } else {
          // Enter: 复制密码
          copyPassword();
        }
      }
      break;

    case "u":
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        copyUsername();
      }
      break;

    case "t":
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        copyTotp();
      }
      break;

    case "b":
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        openUrl();
      }
      break;

    case "Escape":
      e.preventDefault();
      hideWindow();
      break;
  }
}

// 滚动到选中项
function scrollToSelected() {
  nextTick(() => {
    const selectedEl = resultList.value?.querySelector(".result-item.selected");
    selectedEl?.scrollIntoView({ block: "nearest" });
  });
}

// 复制密码
async function copyPassword() {
  const entry = searchResults.value[selectedIndex.value];
  if (!entry) return;

  try {
    const res: any = await invoke("get_entry", { id: entry.id });
    if (res.success && res.data?.password) {
      await invoke("copy_to_clipboard", {
        text: res.data.password,
        clearAfter: 20,
      });
      message.success("密码已复制，20秒后自动清空");
      hideWindow();
    } else {
      message.error(res.error || "获取密码失败");
    }
  } catch (e: any) {
    if (e.toString().includes("locked") || e.toString().includes("锁定")) {
      isLocked.value = true;
      message.error("保险库已锁定");
    } else {
      message.error("复制失败");
    }
  }
}

// 复制用户名
async function copyUsername() {
  const entry = searchResults.value[selectedIndex.value];
  if (!entry?.username) {
    message.warning("该条目没有用户名");
    return;
  }

  try {
    await invoke("copy_to_clipboard", {
      text: entry.username,
      clearAfter: 0,
    });
    message.success("用户名已复制");
    hideWindow();
  } catch (e) {
    message.error("复制失败");
  }
}

// 复制 TOTP
async function copyTotp() {
  const entry = searchResults.value[selectedIndex.value];
  if (!entry?.totp_secret) {
    message.warning("该条目没有 TOTP");
    return;
  }

  try {
    const res: any = await invoke("get_totp", { secret: entry.totp_secret });
    // get_totp 返回 ApiResponse<(String, u64)>，data 是元组 [验证码, 剩余秒数]
    const code = res.data?.[0] || res[0];
    if (code) {
      await invoke("copy_to_clipboard", {
        text: code,
        clearAfter: 30,
      });
      message.success("验证码已复制，30秒后自动清空");
      hideWindow();
    } else {
      message.error("获取验证码失败");
    }
  } catch (e) {
    message.error("获取验证码失败");
  }
}

// 打开 URL
async function openUrl() {
  const entry = searchResults.value[selectedIndex.value];
  if (!entry?.url) {
    message.warning("该条目没有 URL");
    return;
  }

  try {
    await invoke("open_url", { url: entry.url });
    hideWindow();
  } catch (e) {
    message.error("打开链接失败");
  }
}

// 隐藏窗口
function hideWindow() {
  appWindow.hide();
}

// 获取URL的hostname
function getHostname(url: string): string {
  try {
    return new URL(url).hostname;
  } catch (e) {
    console.error("操作失败:", e);
    return url;
  }
}

// 点击窗口外部关闭
function handleBlur(e: FocusEvent) {
  // 锁定状态下不自动关闭
  if (isLocked.value) return;

  // 检查焦点是否移到了窗口外部
  if (!e.relatedTarget || !(appWindow as any).contains?.(e.relatedTarget)) {
    // 延迟关闭，避免点击结果项时立即关闭
    setTimeout(() => {
      if (document.activeElement === document.body) {
        hideWindow();
      }
    }, 100);
  }
}

onMounted(() => {
  nextTick(() => {
    searchInput.value?.focus();
  });
});
</script>

<template>
  <div class="quick-search-root" @keydown="handleKeydown">
    <!-- 搜索框 -->
    <div class="search-header" :class="{ disabled: isLocked }">
      <div class="search-input-wrap">
        <SearchOutlined class="search-icon" />
        <input
          ref="searchInput"
          v-model="searchQuery"
          class="search-input"
          placeholder="搜索密码、用户名、URL..."
          :disabled="isLocked"
          autofocus
          @blur="handleBlur"
        />
        <div class="search-shortcut">
          <kbd>Esc</kbd> 关闭
        </div>
      </div>
    </div>

    <!-- 搜索结果 -->
    <div class="search-results" ref="resultList">
      <!-- 锁定提示 -->
      <div v-if="isLocked" class="result-locked">
        <LockOutlined class="locked-icon" />
        <div class="locked-title">保险库已锁定</div>
        <div class="locked-desc">请先在主窗口中解锁保险库</div>
        <button class="locked-btn" @click="hideWindow">
          关闭并解锁
        </button>
      </div>

      <div v-else-if="loading" class="result-loading">
        <div class="loading-spinner" />
        <span>搜索中...</span>
      </div>

      <div v-else-if="searchQuery && searchResults.length === 0" class="result-empty">
        <SearchOutlined class="empty-icon" />
        <span>未找到匹配的条目</span>
      </div>

      <div v-else-if="!searchQuery" class="result-hint">
        <div class="hint-title">快速搜索</div>
        <div class="hint-shortcuts">
          <div class="shortcut-item">
            <kbd>↑</kbd> <kbd>↓</kbd> 选择条目
          </div>
          <div class="shortcut-item">
            <kbd>Enter</kbd> 复制密码
          </div>
          <div class="shortcut-item">
            <kbd>Ctrl</kbd> + <kbd>U</kbd> 复制用户名
          </div>
          <div class="shortcut-item">
            <kbd>Ctrl</kbd> + <kbd>T</kbd> 复制验证码
          </div>
          <div class="shortcut-item">
            <kbd>Ctrl</kbd> + <kbd>B</kbd> 打开链接
          </div>
        </div>
      </div>

      <template v-else>
        <div
          v-for="(entry, index) in searchResults"
          :key="entry.id"
          class="result-item"
          :class="{ selected: index === selectedIndex }"
          @click="selectedIndex = index"
          @dblclick="copyPassword"
        >
          <div class="result-icon">
            <GlobalOutlined v-if="entry.url" />
            <KeyOutlined v-else />
          </div>
          <div class="result-content">
            <div class="result-title">{{ entry.title }}</div>
            <div class="result-meta">
              <span v-if="entry.username" class="meta-item">
                <UserOutlined /> {{ entry.username }}
              </span>
              <span v-if="entry.url" class="meta-item">
                <LinkOutlined /> {{ getHostname(entry.url) }}
              </span>
              <span v-if="entry.totp_secret" class="meta-item">
                <ClockCircleOutlined /> TOTP
              </span>
            </div>
          </div>
          <div class="result-actions">
            <CopyOutlined class="action-icon" title="复制密码" />
          </div>
        </div>
      </template>
    </div>

    <!-- 底部快捷键提示 -->
    <div v-if="searchResults.length > 0" class="search-footer">
      <div class="footer-shortcuts">
        <span class="shortcut-hint">
          <kbd>Enter</kbd> 复制密码
        </span>
        <span class="shortcut-hint">
          <kbd>Ctrl+U</kbd> 用户名
        </span>
        <span class="shortcut-hint">
          <kbd>Ctrl+T</kbd> 验证码
        </span>
        <span class="shortcut-hint">
          <kbd>Ctrl+B</kbd> 打开链接
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.quick-search-root {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--bg-base, #0F172A);
  color: var(--text-primary, #e2e8f0);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  overflow: hidden;
}

/* 搜索框 */
.search-header {
  padding: 16px;
  border-bottom: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
}

.search-header.disabled {
  opacity: 0.5;
  pointer-events: none;
}

.search-input-wrap {
  display: flex;
  align-items: center;
  gap: 12px;
  background: var(--bg-elevated, rgba(255, 255, 255, 0.05));
  border: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
  border-radius: 8px;
  padding: 12px 16px;
}

.search-icon {
  color: var(--text-tertiary, #64748b);
  font-size: 18px;
}

.search-input {
  flex: 1;
  background: transparent;
  border: none;
  outline: none;
  color: var(--text-primary, #e2e8f0);
  font-size: 16px;
  line-height: 1.5;
}

.search-input::placeholder {
  color: var(--text-tertiary, #64748b);
}

.search-shortcut {
  display: flex;
  align-items: center;
  gap: 4px;
  color: var(--text-tertiary, #64748b);
  font-size: 12px;
}

/* 搜索结果 */
.search-results {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.result-loading,
.result-empty,
.result-hint,
.result-locked {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 40px 20px;
  color: var(--text-tertiary, #64748b);
}

.empty-icon {
  font-size: 32px;
  opacity: 0.5;
}

/* 锁定提示 */
.locked-icon {
  font-size: 48px;
  color: var(--color-primary, #6366f1);
  opacity: 0.8;
}

.locked-title {
  font-size: 18px;
  font-weight: 600;
  color: var(--text-primary, #e2e8f0);
  margin-top: 8px;
}

.locked-desc {
  font-size: 14px;
  color: var(--text-secondary, #94a3b8);
}

.locked-btn {
  margin-top: 16px;
  padding: 8px 24px;
  background: var(--color-primary, #6366f1);
  border: none;
  border-radius: 8px;
  color: white;
  font-size: 14px;
  cursor: pointer;
  transition: background 0.15s ease;
}

.locked-btn:hover {
  background: var(--color-primary-hover, #4f46e5);
}

.hint-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-secondary, #94a3b8);
  margin-bottom: 8px;
}

.hint-shortcuts {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.shortcut-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
}

/* 结果项 */
.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.15s ease;
}

.result-item:hover {
  background: var(--bg-elevated, rgba(255, 255, 255, 0.05));
}

.result-item.selected {
  background: var(--color-primary-bg, rgba(99, 102, 241, 0.2));
}

.result-icon {
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--bg-elevated, rgba(255, 255, 255, 0.05));
  border-radius: 8px;
  color: var(--color-primary, #6366f1);
  font-size: 16px;
}

.result-content {
  flex: 1;
  min-width: 0;
}

.result-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary, #e2e8f0);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.result-meta {
  display: flex;
  gap: 12px;
  margin-top: 4px;
}

.meta-item {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--text-tertiary, #64748b);
}

.result-actions {
  opacity: 0;
  transition: opacity 0.15s ease;
}

.result-item:hover .result-actions,
.result-item.selected .result-actions {
  opacity: 1;
}

.action-icon {
  color: var(--text-secondary, #94a3b8);
  cursor: pointer;
}

.action-icon:hover {
  color: var(--color-primary, #6366f1);
}

/* 底部提示 */
.search-footer {
  padding: 8px 16px;
  border-top: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
  background: var(--bg-header, rgba(255, 255, 255, 0.02));
}

.footer-shortcuts {
  display: flex;
  justify-content: center;
  gap: 16px;
}

.shortcut-hint {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--text-tertiary, #64748b);
}

/* 键盘按键样式 */
kbd {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  background: var(--bg-elevated, rgba(255, 255, 255, 0.1));
  border: 1px solid var(--border-light, rgba(255, 255, 255, 0.15));
  border-radius: 4px;
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  font-size: 11px;
  color: var(--text-secondary, #94a3b8);
}

/* 加载动画 */
.loading-spinner {
  width: 20px;
  height: 20px;
  border: 2px solid var(--border-light, rgba(255, 255, 255, 0.1));
  border-top-color: var(--color-primary, #6366f1);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
