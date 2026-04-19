<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  LockOutlined,
  KeyOutlined,
  MinusOutlined,
  BorderOutlined,
  CloseOutlined,
} from "@ant-design/icons-vue";
import {
  createVault,
  unlockVault,
  vaultExists as checkVaultExists,
  getHint,
} from "@/api/vault";
import { useVaultStore } from "@/stores/vault";
import { useThemeStore } from "@/stores/theme";
import { message } from "ant-design-vue";
import { getCurrentWindow } from "@tauri-apps/api/window";

const vaultStore = useVaultStore();
const themeStore = useThemeStore();
const router = useRouter();
const appWindow = getCurrentWindow();

const password = ref("");
const confirmPassword = ref("");
const hint = ref("");
const vaultExists = ref(false);
const loading = ref(false);
const passwordVisible = ref(false);
const confirmPasswordVisible = ref(false);

onMounted(async () => {
  try {
    vaultExists.value = await checkVaultExists();
    if (vaultExists.value) {
      hint.value = await getHint();
    }
  } catch {
    // ignore
  }
});

const isFormValid = computed(() => {
  return password.value.length >= 8 && password.value === confirmPassword.value;
});

const passwordStrength = computed(() => {
  const pwd = password.value;
  if (!pwd) return null;

  const len = pwd.length;
  const hasLower = /[a-z]/.test(pwd);
  const hasUpper = /[A-Z]/.test(pwd);
  const hasDigit = /[0-9]/.test(pwd);
  const hasSymbol = /[^a-zA-Z0-9]/.test(pwd);

  let score = 0;
  if (len >= 8) score++;
  if (len >= 12) score++;
  if (len >= 16) score++;
  if (hasLower) score++;
  if (hasUpper) score++;
  if (hasDigit) score++;
  if (hasSymbol) score++;

  if (score <= 2) return { text: "弱", class: "strength-weak", percent: 25 };
  if (score <= 4) return { text: "中", class: "strength-medium", percent: 50 };
  if (score <= 6) return { text: "强", class: "strength-strong", percent: 75 };
  return { text: "非常强", class: "strength-very-strong", percent: 100 };
});

async function handleCreate() {
  if (password.value !== confirmPassword.value) {
    message.error("两次输入的密码不一致");
    return;
  }

  if (password.value.length < 8) {
    message.error("密码长度至少 8 位");
    return;
  }

  loading.value = true;
  try {
    const result = await createVault(password.value, hint.value);
    if (result.success) {
      vaultStore.unlock();
      router.push("/list");
      message.success("Vault 创建成功");
    } else {
      message.error(result.error || "创建失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}

async function handleUnlock() {
  if (!password.value) {
    message.error("请输入主密码");
    return;
  }

  loading.value = true;
  try {
    if (!vaultExists.value) {
      message.error("Vault 不存在，请先创建");
      loading.value = false;
      return;
    }

    const result = await unlockVault(password.value);

    if (result.success) {
      vaultStore.unlock();
      router.push("/list");
      message.success("解锁成功");
    } else {
      message.error(result.error || "解锁失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="unlock-root">
    <!-- 自定义标题栏 -->
    <div class="titlebar" data-tauri-drag-region>
      <div class="titlebar-left" data-tauri-drag-region>
        <LockOutlined class="titlebar-icon" />
        <span class="titlebar-text">byte-pass</span>
      </div>
      <div class="titlebar-right">
        <button class="win-btn" title="切换主题" @click="themeStore.setMode(themeStore.isDark ? 'light' : 'dark')">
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
        <span class="win-divider" />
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

    <!-- 主内容区 -->
    <div class="unlock-content">
      <!-- 左侧品牌区 -->
      <div class="brand-side">
        <div class="brand-inner">
          <div class="brand-icon">
            <LockOutlined />
          </div>
          <h1 class="brand-title">byte-pass</h1>
          <p class="brand-desc">安全 · 本地 · 隐私</p>
          <div class="brand-features">
            <div class="feature-item">
              <span class="feature-dot" />
              <span>端到端加密</span>
            </div>
            <div class="feature-item">
              <span class="feature-dot" />
              <span>数据不离开设备</span>
            </div>
            <div class="feature-item">
              <span class="feature-dot" />
              <span>开源可审计</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 右侧表单区 -->
      <div class="form-side">
        <div class="form-card">
          <!-- 创建 Vault -->
          <template v-if="!vaultExists">
            <div class="form-header">
              <h2 class="form-title">创建新 Vault</h2>
              <p class="form-subtitle">设置主密码以保护你的密码库</p>
            </div>

            <a-form @finish="handleCreate" layout="vertical" class="form-body">
              <a-form-item label="主密码" name="password" class="form-item">
                <a-input-password
                  v-model:value="password"
                  placeholder="请输入主密码（至少 8 位）"
                  size="large"
                  autofocus
                />
                <div v-if="passwordStrength" class="strength-bar-wrapper">
                  <div class="strength-bar">
                    <div
                      class="strength-bar-fill"
                      :class="passwordStrength.class"
                      :style="{ width: passwordStrength.percent + '%' }"
                    />
                  </div>
                  <span :class="['strength-label', passwordStrength.class]">
                    {{ passwordStrength.text }}
                  </span>
                </div>
              </a-form-item>

              <a-form-item label="确认密码" name="confirmPassword" class="form-item">
                <a-input-password
                  v-model:value="confirmPassword"
                  placeholder="请再次输入主密码"
                  size="large"
                />
              </a-form-item>

              <a-form-item label="密码提示（可选）" name="hint" class="form-item">
                <a-input
                  v-model:value="hint"
                  placeholder="帮助你记住密码的提示"
                  size="large"
                />
              </a-form-item>

              <a-button
                type="primary"
                html-type="submit"
                block
                size="large"
                :disabled="!isFormValid"
                :loading="loading"
                class="submit-btn"
              >
                创建 Vault
              </a-button>
            </a-form>
          </template>

          <!-- 解锁 Vault -->
          <template v-else>
            <div class="form-header">
              <div class="unlock-icon-wrap">
                <LockOutlined class="unlock-icon" />
              </div>
              <h2 class="form-title">欢迎回来</h2>
              <p class="form-subtitle">输入主密码解锁你的密码库</p>
            </div>

            <a-form layout="vertical" class="form-body">
              <a-form-item label="主密码" name="password" class="form-item">
                <a-input-password
                  v-model:value="password"
                  placeholder="请输入主密码"
                  size="large"
                  autofocus
                  @pressEnter="handleUnlock"
                />
              </a-form-item>

              <div v-if="hint" class="hint-section">
                <KeyOutlined class="hint-icon" />
                <span class="hint-text">{{ hint }}</span>
              </div>

              <a-button
                type="primary"
                block
                size="large"
                :loading="loading"
                class="submit-btn"
                @click="handleUnlock"
              >
                解锁
              </a-button>
            </a-form>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.unlock-root {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  background: var(--bg-base);
  z-index: 1000;
}

/* ========== 标题栏 ========== */
.titlebar {
  height: 40px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px 0 14px;
  flex-shrink: 0;
  user-select: none;
  border-bottom: 1px solid var(--border-frame);
  background: var(--bg-header);
}

.titlebar-left {
  display: flex;
  align-items: center;
  gap: 8px;
}

.titlebar-icon {
  font-size: 14px;
  color: var(--color-primary);
}

.titlebar-text {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  font-family: "JetBrains Mono", monospace;
  letter-spacing: 0.5px;
}

.titlebar-right {
  display: flex;
  align-items: center;
  gap: 2px;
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

.win-divider {
  width: 1px;
  height: 16px;
  background: var(--border-base);
  margin: 0 6px;
}

.theme-icon {
  width: 15px;
  height: 15px;
  flex-shrink: 0;
}

/* ========== 主内容区 ========== */
.unlock-content {
  flex: 1;
  display: flex;
  overflow: hidden;
}

/* ========== 左侧品牌区 ========== */
.brand-side {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-primary-bg);
  position: relative;
  overflow: hidden;
}

.brand-side::before {
  content: "";
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 30% 50%, var(--color-primary-bg) 0%, transparent 70%);
  opacity: 0.6;
}

.brand-inner {
  position: relative;
  z-index: 1;
  text-align: center;
  padding: 40px;
}

.brand-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 80px;
  height: 80px;
  background: var(--color-primary);
  border-radius: 20px;
  margin-bottom: 24px;
  font-size: 36px;
  color: #fff;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.15);
}

.brand-title {
  font-size: 32px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 8px 0;
  font-family: "JetBrains Mono", monospace;
  letter-spacing: 1px;
}

.brand-desc {
  font-size: 15px;
  color: var(--text-tertiary);
  margin: 0 0 36px 0;
  letter-spacing: 4px;
}

.brand-features {
  display: flex;
  flex-direction: column;
  gap: 14px;
  align-items: flex-start;
  margin: 0 auto;
  max-width: 180px;
}

.feature-item {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 14px;
  color: var(--text-secondary);
}

.feature-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--color-primary);
  flex-shrink: 0;
}

/* ========== 右侧表单区 ========== */
.form-side {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 40px;
  background: var(--bg-base);
}

.form-card {
  width: 100%;
  max-width: 380px;
}

.form-header {
  margin-bottom: 32px;
  text-align: center;
}

.unlock-icon-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 56px;
  height: 56px;
  background: var(--color-primary-bg);
  border-radius: 16px;
  margin-bottom: 20px;
}

.unlock-icon {
  font-size: 24px;
  color: var(--color-primary);
}

.form-title {
  font-size: 22px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 6px 0;
}

.form-subtitle {
  font-size: 14px;
  color: var(--text-tertiary);
  margin: 0;
}

.form-body {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.form-item {
  margin-bottom: 16px;
}

.submit-btn {
  height: 44px;
  font-size: 15px;
  font-weight: 600;
  border-radius: var(--radius-md);
  margin-top: 8px;
}

/* ========== 密码强度条 ========== */
.strength-bar-wrapper {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 8px;
}

.strength-bar {
  flex: 1;
  height: 4px;
  background: var(--bg-input);
  border-radius: 2px;
  overflow: hidden;
}

.strength-bar-fill {
  height: 100%;
  border-radius: 2px;
  transition: width 0.3s ease, background 0.3s ease;
}

.strength-bar-fill.strength-weak {
  background: var(--color-danger);
}

.strength-bar-fill.strength-medium {
  background: var(--color-warning);
}

.strength-bar-fill.strength-strong {
  background: var(--color-success);
}

.strength-bar-fill.strength-very-strong {
  background: var(--color-primary);
}

.strength-label {
  font-size: 12px;
  font-weight: 500;
  flex-shrink: 0;
}

.strength-label.strength-weak {
  color: var(--color-danger);
}

.strength-label.strength-medium {
  color: var(--color-warning);
}

.strength-label.strength-strong {
  color: var(--color-success);
}

.strength-label.strength-very-strong {
  color: var(--color-primary);
}

/* ========== 提示区 ========== */
.hint-section {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: 10px 14px;
  background: var(--bg-input);
  border-radius: var(--radius-md);
  margin-bottom: 20px;
  border: 1px solid var(--border-base);
}

.hint-icon {
  color: var(--text-tertiary);
  font-size: 14px;
}

.hint-text {
  font-size: 13px;
  color: var(--text-secondary);
}

/* ========== 响应式：窄屏隐藏品牌区 ========== */
@media (max-width: 768px) {
  .brand-side {
    display: none;
  }

  .form-side {
    padding: 24px;
  }
}
</style>
