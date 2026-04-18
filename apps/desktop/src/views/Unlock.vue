<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { LockOutlined, KeyOutlined } from "@ant-design/icons-vue";
import {
  createVault,
  unlockVault,
  vaultExists as checkVaultExists,
  getHint,
} from "@/api/vault";

const router = useRouter();

const password = ref("");
const confirmPassword = ref("");
const hint = ref("");
const error = ref("");
const vaultExists = ref(false);
const loading = ref(false);

onMounted(async () => {
  try {
    vaultExists.value = await checkVaultExists();
    if (vaultExists.value) {
      hint.value = await getHint();
    }
  } catch (e) {
    console.error("检查 vault 状态失败:", e);
  }
});

const isFormValid = computed(() => {
  return password.value.length >= 8 && password.value === confirmPassword.value;
});

const passwordStrength = computed(() => {
  const pwd = password.value;
  if (!pwd) return "";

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

  if (score <= 2) return { text: "弱", class: "strength-weak" };
  if (score <= 4) return { text: "中", class: "strength-medium" };
  if (score <= 6) return { text: "强", class: "strength-strong" };
  return { text: "非常强", class: "strength-very-strong" };
});

async function handleCreate() {
  error.value = "";

  if (password.value !== confirmPassword.value) {
    error.value = "两次输入的密码不一致";
    return;
  }

  if (password.value.length < 8) {
    error.value = "密码长度至少 8 位";
    return;
  }

  loading.value = true;
  try {
    const result = await createVault(password.value, hint.value);
    if (result.success) {
      router.push("/list");
    } else {
      error.value = result.error || "创建失败";
    }
  } catch (e: any) {
    error.value = e.toString();
  } finally {
    loading.value = false;
  }
}

async function handleUnlock() {
  error.value = "";
  loading.value = true;

  try {
    const result = await unlockVault(password.value);
    if (result.success) {
      router.push("/list");
    } else {
      error.value = result.error || "解锁失败";
    }
  } catch (e: any) {
    error.value = e.toString();
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="unlock-container">
    <div class="unlock-card">
      <div class="logo-section">
        <div class="logo-icon">
          <LockOutlined />
        </div>
        <h1 class="logo-title">byte-pass</h1>
        <p class="logo-subtitle">本地优先的密码管理器</p>
      </div>

      <!-- 创建 Vault -->
      <div v-if="!vaultExists" class="form-section">
        <h2 class="section-title">创建新 Vault</h2>
        <a-form @finish="handleCreate" layout="vertical">
          <a-form-item label="主密码" name="password">
            <a-input-password
              v-model:value="password"
              placeholder="请输入主密码（至少 8 位）"
              size="large"
            />
            <div v-if="passwordStrength" class="password-strength">
              <span :class="['strength-badge', passwordStrength.class]">
                {{ passwordStrength.text }}
              </span>
            </div>
          </a-form-item>

          <a-form-item label="确认密码" name="confirmPassword">
            <a-input-password
              v-model:value="confirmPassword"
              placeholder="请再次输入主密码"
              size="large"
            />
          </a-form-item>

          <a-form-item label="密码提示（可选）" name="hint">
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
          >
            创建 Vault
          </a-button>
        </a-form>
      </div>

      <!-- 解锁 Vault -->
      <div v-else class="form-section">
        <h2 class="section-title">解锁 Vault</h2>
        <a-form @finish="handleUnlock" layout="vertical">
          <a-form-item label="主密码" name="password">
            <a-input-password
              v-model:value="password"
              placeholder="请输入主密码"
              size="large"
              autofocus
            />
          </a-form-item>

          <div v-if="hint" class="hint-section">
            <KeyOutlined class="hint-icon" />
            <span class="hint-text">{{ hint }}</span>
          </div>

          <a-button
            type="primary"
            html-type="submit"
            block
            size="large"
            :loading="loading"
          >
            解锁
          </a-button>
        </a-form>
      </div>

      <div v-if="error" class="error-message">
        {{ error }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.unlock-container {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100vh;
  background: var(--bg-base);
  padding: var(--spacing-xl);
}

.unlock-card {
  background: var(--bg-elevated);
  border-radius: var(--radius-lg);
  padding: var(--spacing-2xl);
  width: 100%;
  max-width: 420px;
  box-shadow: var(--shadow-lg);
  border: 1px solid var(--border-base);
}

.logo-section {
  text-align: center;
  margin-bottom: var(--spacing-2xl);
}

.logo-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 64px;
  height: 64px;
  background: var(--color-primary-bg);
  border-radius: var(--radius-lg);
  margin-bottom: var(--spacing-md);
  font-size: 28px;
  color: var(--color-primary);
}

.logo-title {
  font-size: 24px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 var(--spacing-xs) 0;
  font-family: "JetBrains Mono", monospace;
}

.logo-subtitle {
  font-size: 14px;
  color: var(--text-tertiary);
  margin: 0;
}

.form-section {
  margin-bottom: var(--spacing-lg);
}

.section-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 var(--spacing-lg) 0;
}

.password-strength {
  margin-top: var(--spacing-xs);
}

.strength-badge {
  display: inline-block;
  padding: 2px 8px;
  border-radius: var(--radius-xs);
  font-size: 12px;
  font-weight: 500;
}

.strength-weak {
  background: var(--color-danger-bg);
  color: var(--color-danger);
}

.strength-medium {
  background: var(--color-warning-bg);
  color: var(--color-warning);
}

.strength-strong {
  background: var(--color-success-bg);
  color: var(--color-success);
}

.strength-very-strong {
  background: var(--color-primary-bg);
  color: var(--color-primary);
}

.hint-section {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-md);
  background: var(--bg-input);
  border-radius: var(--radius-md);
  margin-bottom: var(--spacing-lg);
}

.hint-icon {
  color: var(--text-tertiary);
}

.hint-text {
  font-size: 13px;
  color: var(--text-secondary);
}

.error-message {
  margin-top: var(--spacing-md);
  padding: var(--spacing-md);
  background: var(--color-danger-bg);
  color: var(--color-danger);
  border-radius: var(--radius-md);
  font-size: 13px;
  text-align: center;
}
</style>
