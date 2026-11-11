<script setup lang="ts">
/**
 * 快速添加窗口
 *
 * 全局快捷键 Alt+N 呼出，支持：
 * - 快速创建密码条目（名称、用户名、密码、URL）
 * - 密码自动生成
 * - Enter 保存，Esc 关闭
 */
import { ref, computed, onMounted, onUnmounted, nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import {
  PlusOutlined,
  UserOutlined,
  KeyOutlined,
  LinkOutlined,
  SafetyOutlined,
  CloseOutlined,
  LockOutlined,
} from "@ant-design/icons-vue";
import { message } from "ant-design-vue";

const appWindow = getCurrentWindow();

const title = ref("");
const username = ref("");
const password = ref("");
const url = ref("");
const loading = ref(false);
const isLocked = ref(false);
const titleInput = ref<HTMLInputElement | null>(null);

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
const unlisten = listen("quick-add:show", () => {
  title.value = "";
  username.value = "";
  password.value = "";
  url.value = "";
  isLocked.value = false;
  checkLockStatus();
  nextTick(() => {
    titleInput.value?.focus();
  });
});

onUnmounted(() => {
  unlisten.then((fn) => fn());
  unlistenLock.then((fn) => fn());
  if (lockPollTimer) clearInterval(lockPollTimer);
});

// 锁定联动：清除已输入的敏感内容并隐藏窗口
function onLocked() {
  title.value = "";
  username.value = "";
  password.value = "";
  url.value = "";
  isLocked.value = true;
  appWindow.hide();
}
const unlistenLock = listen("vault:locked", onLocked);

// 兜底轮询：覆盖宏自动锁定不广播事件的路径
let lockPollTimer: ReturnType<typeof setInterval> | null = setInterval(async () => {
  try {
    const locked: boolean = await invoke("is_vault_locked");
    if (locked && !isLocked.value) onLocked();
  } catch {
    // ignore
  }
}, 5000);

// 表单验证
const isValid = computed(() => {
  return title.value.trim().length > 0 && password.value.length >= 8;
});

// 生成随机密码
async function generatePassword() {
  try {
    const result: any = await invoke("generate_password", {
      options: {
        length: 16,  // 修复：length 应在 options 内
        use_lowercase: true,
        use_uppercase: true,
        use_digits: true,
        use_symbols: true,
        exclude_ambiguous: true,
      },
    });
    password.value = result.data || result;
  } catch (e) {
    message.error("生成密码失败");
  }
}

// 保存条目
async function handleSave() {
  if (isLocked.value) {
    message.warning("请先在主窗口中解锁保险库");
    return;
  }

  if (!isValid.value) {
    if (!title.value.trim()) {
      message.warning("请输入名称");
    } else if (password.value.length < 8) {
      message.warning("密码长度至少 8 位");
    }
    return;
  }

  loading.value = true;
  try {
    await invoke("create_entry", {
      entry: {
        title: title.value.trim(),
        username: username.value.trim() || "",
        password: password.value,
        url: url.value.trim() || "",
        note: "",  // 修复：notes → note
        category: "",
        tags: [],
        totp_secret: "",
      },
    });
    message.success("创建成功");
    hideWindow();
  } catch (e: any) {
    const errStr = e.toString();
    if (errStr.includes("locked") || errStr.includes("锁定")) {
      isLocked.value = true;
      message.error("保险库已锁定，请先解锁");
    } else {
      message.error(errStr || "创建失败");
    }
  } finally {
    loading.value = false;
  }
}

// 键盘事件处理
function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    e.preventDefault();
    hideWindow();
  } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    handleSave();
  }
}

// 隐藏窗口
function hideWindow() {
  appWindow.hide();
}
</script>

<template>
  <div class="quick-add-root" @keydown="handleKeydown">
    <!-- 标题栏 -->
    <div class="add-header">
      <div class="header-title">
        <PlusOutlined />
        <span>快速添加</span>
      </div>
      <button class="close-btn" @click="hideWindow">
        <CloseOutlined />
      </button>
    </div>

    <!-- 锁定提示 -->
    <div v-if="isLocked" class="add-locked">
      <LockOutlined class="locked-icon" />
      <div class="locked-title">保险库已锁定</div>
      <div class="locked-desc">请先在主窗口中解锁保险库</div>
      <button class="locked-btn" @click="hideWindow">
        关闭并解锁
      </button>
    </div>

    <!-- 表单 -->
    <div v-else class="add-form">
      <div class="form-item">
        <div class="form-label">
          <span class="label-text">名称</span>
          <span class="label-required">*</span>
        </div>
        <input
          ref="titleInput"
          v-model="title"
          class="form-input"
          placeholder="例如：GitHub、Gmail"
          autofocus
        />
      </div>

      <div class="form-item">
        <div class="form-label">
          <span class="label-text">用户名</span>
        </div>
        <div class="input-with-icon">
          <UserOutlined class="input-icon" />
          <input
            v-model="username"
            class="form-input"
            placeholder="邮箱或用户名"
          />
        </div>
      </div>

      <div class="form-item">
        <div class="form-label">
          <span class="label-text">密码</span>
          <span class="label-required">*</span>
        </div>
        <div class="password-row">
          <div class="input-with-icon">
            <KeyOutlined class="input-icon" />
            <input
              v-model="password"
              type="password"
              class="form-input"
              placeholder="至少 8 位"
            />
          </div>
          <button class="generate-btn" @click="generatePassword" title="生成随机密码">
            <SafetyOutlined />
            <span>生成</span>
          </button>
        </div>
      </div>

      <div class="form-item">
        <div class="form-label">
          <span class="label-text">网址</span>
          <span class="label-optional">可选</span>
        </div>
        <div class="input-with-icon">
          <LinkOutlined class="input-icon" />
          <input
            v-model="url"
            class="form-input"
            placeholder="https://example.com"
          />
        </div>
      </div>
    </div>

    <!-- 底部操作 -->
    <div class="add-footer">
      <div class="footer-shortcuts">
        <kbd>Ctrl</kbd> + <kbd>Enter</kbd> 保存
        <span class="separator">|</span>
        <kbd>Esc</kbd> 取消
      </div>
      <button
        class="save-btn"
        :class="{ disabled: !isValid }"
        :disabled="!isValid || loading"
        @click="handleSave"
      >
        {{ loading ? "保存中..." : "保存" }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.quick-add-root {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--bg-base, #0F172A);
  color: var(--text-primary, #e2e8f0);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  overflow: hidden;
}

/* 标题栏 */
.add-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 20px;
  border-bottom: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
}

.header-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary, #e2e8f0);
}

.close-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--text-tertiary, #64748b);
  cursor: pointer;
  transition: all 0.15s ease;
}

.close-btn:hover {
  background: var(--bg-elevated, rgba(255, 255, 255, 0.1));
  color: var(--text-primary, #e2e8f0);
}

/* 锁定提示 */
.add-locked {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 40px 20px;
  color: var(--text-tertiary, #64748b);
}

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

/* 表单 */
.add-form {
  flex: 1;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  overflow-y: auto;
}

.form-item {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.form-label {
  display: flex;
  align-items: center;
  gap: 4px;
}

.label-text {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary, #94a3b8);
}

.label-required {
  color: #ef4444;
  font-size: 12px;
}

.label-optional {
  font-size: 12px;
  color: var(--text-tertiary, #64748b);
}

.form-input {
  width: 100%;
  padding: 10px 12px;
  background: var(--bg-elevated, rgba(255, 255, 255, 0.05));
  border: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
  border-radius: 8px;
  color: var(--text-primary, #e2e8f0);
  font-size: 14px;
  outline: none;
  transition: border-color 0.15s ease;
}

.form-input:focus {
  border-color: var(--color-primary, #6366f1);
}

.form-input::placeholder {
  color: var(--text-tertiary, #64748b);
}

.input-with-icon {
  position: relative;
}

.input-with-icon .form-input {
  padding-left: 36px;
}

.input-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--text-tertiary, #64748b);
  font-size: 14px;
}

.password-row {
  display: flex;
  gap: 8px;
}

.password-row .input-with-icon {
  flex: 1;
}

.generate-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 16px;
  background: var(--bg-elevated, rgba(255, 255, 255, 0.05));
  border: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
  border-radius: 8px;
  color: var(--color-primary, #6366f1);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s ease;
  white-space: nowrap;
}

.generate-btn:hover {
  background: var(--color-primary-bg, rgba(99, 102, 241, 0.1));
  border-color: var(--color-primary, #6366f1);
}

/* 底部操作 */
.add-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 20px;
  border-top: 1px solid var(--border-light, rgba(255, 255, 255, 0.1));
  background: var(--bg-header, rgba(255, 255, 255, 0.02));
}

.footer-shortcuts {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-tertiary, #64748b);
}

.separator {
  color: var(--border-light, rgba(255, 255, 255, 0.1));
}

.save-btn {
  padding: 8px 24px;
  background: var(--color-primary, #6366f1);
  border: none;
  border-radius: 8px;
  color: white;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.save-btn:hover:not(.disabled) {
  background: var(--color-primary-hover, #4f46e5);
}

.save-btn.disabled {
  opacity: 0.5;
  cursor: not-allowed;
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
</style>
