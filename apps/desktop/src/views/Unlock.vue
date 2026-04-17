<template>
  <div class="unlock-container">
    <div class="unlock-card">
      <div class="logo-section">
        <h1 class="logo-title">byte-pass</h1>
        <p class="logo-subtitle">本地优先的密码管理器</p>
      </div>

      <div v-if="!vaultExists" class="create-section">
        <h2 class="section-title">创建新 Vault</h2>
        <form @submit.prevent="handleCreate">
          <div class="form-group">
            <label class="form-label">主密码</label>
            <input
              v-model="password"
              type="password"
              class="form-input"
              placeholder="请输入主密码"
              required
            />
            <div v-if="passwordStrength" class="password-strength">
              <span :class="['strength-badge', strengthClass]">
                {{ passwordStrength }}
              </span>
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">确认密码</label>
            <input
              v-model="confirmPassword"
              type="password"
              class="form-input"
              placeholder="请再次输入主密码"
              required
            />
          </div>

          <div class="form-group">
            <label class="form-label">密码提示（可选）</label>
            <input
              v-model="hint"
              type="text"
              class="form-input"
              placeholder="帮助你记住密码的提示"
            />
          </div>

          <button type="submit" class="btn-primary" :disabled="!isFormValid">
            创建 Vault
          </button>
        </form>
      </div>

      <div v-else class="unlock-section">
        <h2 class="section-title">解锁 Vault</h2>
        <form @submit.prevent="handleUnlock">
          <div class="form-group">
            <label class="form-label">主密码</label>
            <input
              v-model="password"
              type="password"
              class="form-input"
              placeholder="请输入主密码"
              required
            />
          </div>

          <div v-if="hint" class="hint-section">
            <p class="hint-text">💡 提示: {{ hint }}</p>
          </div>

          <button type="submit" class="btn-primary">
            解锁
          </button>
        </form>
      </div>

      <div v-if="error" class="error-message">
        {{ error }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useRouter } from 'vue-router';
import { createVault, unlockVault, vaultExists as checkVaultExists, getHint } from '@/api/vault';

const router = useRouter();

const password = ref('');
const confirmPassword = ref('');
const hint = ref('');
const error = ref('');
const vaultExists = ref(false);
const passwordStrength = ref('');

onMounted(async () => {
  try {
    vaultExists.value = await checkVaultExists();
    if (vaultExists.value) {
      hint.value = await getHint();
    }
  } catch (e) {
    console.error('检查 vault 状态失败:', e);
  }
});

const isFormValid = computed(() => {
  return password.value.length >= 8 && password.value === confirmPassword.value;
});

const strengthClass = computed(() => {
  if (passwordStrength.value === '弱') return 'strength-weak';
  if (passwordStrength.value === '中') return 'strength-medium';
  if (passwordStrength.value === '强') return 'strength-strong';
  return 'strength-very-strong';
});

function checkPasswordStrength(pwd: string) {
  const len = pwd.length;
  const hasLower = /[a-z]/.test(pwd);
  const hasUpper = /[A-Z]/.test(pwd);
  const hasDigit = /[0-9]/.test(pwd);
  const hasSymbol = /[^a-zA-Z0-9]/.test(pwd);

  const score = (len >= 8 ? 1 : 0) + (len >= 12 ? 1 : 0) + (hasLower ? 1 : 0) + (hasUpper ? 1 : 0) + (hasDigit ? 1 : 0) + (hasSymbol ? 1 : 0);

  if (score <= 2) return '弱';
  if (score <= 4) return '中';
  if (score <= 5) return '强';
  return '非常强';
}

async function handleCreate() {
  error.value = '';

  if (password.value !== confirmPassword.value) {
    error.value = '两次输入的密码不一致';
    return;
  }

  if (password.value.length < 8) {
    error.value = '密码长度至少 8 位';
    return;
  }

  try {
    const result = await createVault(password.value, hint.value);
    if (result.success) {
      router.push('/list');
    } else {
      error.value = result.error || '创建失败';
    }
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function handleUnlock() {
  error.value = '';

  try {
    const result = await unlockVault(password.value);
    if (result.success) {
      router.push('/list');
    } else {
      error.value = result.error || '解锁失败';
    }
  } catch (e: any) {
    error.value = e.toString();
  }
}
</script>

<style scoped>
.unlock-container {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100vh;
  background-color: #08090a;
  padding: 20px;
}

.unlock-card {
  background: #0f1011;
  border-radius: 12px;
  padding: 40px;
  width: 100%;
  max-width: 420px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.4);
}

.logo-section {
  text-align: center;
  margin-bottom: 32px;
}

.logo-title {
  font-size: 28px;
  font-weight: 700;
  color: #ffffff;
  margin: 0 0 8px 0;
  font-family: 'JetBrains Mono', monospace;
}

.logo-subtitle {
  font-size: 14px;
  color: #8b8b8b;
  margin: 0;
}

.section-title {
  font-size: 20px;
  font-weight: 600;
  color: #ffffff;
  margin: 0 0 24px 0;
}

.form-group {
  margin-bottom: 20px;
}

.form-label {
  display: block;
  font-size: 13px;
  font-weight: 500;
  color: #a0a0a0;
  margin-bottom: 8px;
}

.form-input {
  width: 100%;
  padding: 12px 16px;
  background: #1a1b1c;
  border: 1px solid #2a2b2c;
  border-radius: 8px;
  color: #ffffff;
  font-size: 14px;
  outline: none;
  transition: border-color 0.2s;
}

.form-input:focus {
  border-color: #5e6ad2;
}

.form-input::placeholder {
  color: #555;
}

.password-strength {
  margin-top: 8px;
}

.strength-badge {
  display: inline-block;
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 12px;
  font-weight: 500;
}

.strength-weak {
  background: #ff4d4f20;
  color: #ff4d4f;
}

.strength-medium {
  background: #faad1420;
  color: #faad14;
}

.strength-strong {
  background: #52c41a20;
  color: #52c41a;
}

.strength-very-strong {
  background: #5e6ad220;
  color: #5e6ad2;
}

.hint-section {
  margin-bottom: 20px;
  padding: 12px;
  background: #1a1b1c;
  border-radius: 8px;
}

.hint-text {
  font-size: 13px;
  color: #8b8b8b;
  margin: 0;
}

.btn-primary {
  width: 100%;
  padding: 12px;
  background: #5e6ad2;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.2s;
}

.btn-primary:hover {
  background: #4f5bc4;
}

.btn-primary:disabled {
  background: #2a2b2c;
  cursor: not-allowed;
}

.error-message {
  margin-top: 16px;
  padding: 12px;
  background: #ff4d4f20;
  color: #ff4d4f;
  border-radius: 8px;
  font-size: 13px;
  text-align: center;
}
</style>
