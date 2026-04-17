<template>
  <div class="generator-container">
    <div class="generator-card">
      <div class="card-header">
        <button class="btn-back" @click="router.push('/list')">
          ← 返回
        </button>
        <h1 class="card-title">密码生成器</h1>
      </div>

      <div class="generator-section">
        <div class="password-preview">
          <div class="password-text">{{ generatedPassword }}</div>
          <div class="password-actions">
            <button class="btn-copy" @click="handleCopy">
              📋 复制
            </button>
            <button class="btn-refresh" @click="generate">
              🔄 刷新
            </button>
          </div>
        </div>

        <div class="options-section">
          <div class="option-group">
            <label class="option-label">密码长度: {{ options.length }}</label>
            <input
              v-model.number="options.length"
              type="range"
              class="range-input"
              min="8"
              max="128"
              @input="generate"
            />
            <div class="range-labels">
              <span>8</span>
              <span>128</span>
            </div>
          </div>

          <div class="option-group">
            <label class="option-label">字符集</label>
            <div class="checkbox-group">
              <label class="checkbox-item">
                <input
                  v-model="options.use_lowercase"
                  type="checkbox"
                  @change="generate"
                />
                <span>小写字母 (a-z)</span>
              </label>
              <label class="checkbox-item">
                <input
                  v-model="options.use_uppercase"
                  type="checkbox"
                  @change="generate"
                />
                <span>大写字母 (A-Z)</span>
              </label>
              <label class="checkbox-item">
                <input
                  v-model="options.use_digits"
                  type="checkbox"
                  @change="generate"
                />
                <span>数字 (0-9)</span>
              </label>
              <label class="checkbox-item">
                <input
                  v-model="options.use_symbols"
                  type="checkbox"
                  @change="generate"
                />
                <span>符号 (!@#$...)</span>
              </label>
            </div>
          </div>

          <div class="option-group">
            <label class="checkbox-item">
              <input
                v-model="options.exclude_ambiguous"
                type="checkbox"
                @change="generate"
              />
              <span>排除易混淆字符 (l, 1, I, 0, O)</span>
            </label>
          </div>
        </div>
      </div>

      <div class="info-section">
        <h3 class="info-title">密码强度</h3>
        <div class="strength-bar">
          <div
            class="strength-fill"
            :style="{ width: strengthPercent + '%' }"
            :class="strengthClass"
          ></div>
        </div>
        <p class="strength-text">{{ strengthText }}</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useRouter } from 'vue-router';
import { generatePassword, copyToClipboard } from '@/api/vault';
import type { PasswordOptions } from '@/api/vault';

const router = useRouter();

const generatedPassword = ref('');

const options = ref<PasswordOptions>({
  length: 20,
  use_lowercase: true,
  use_uppercase: true,
  use_digits: true,
  use_symbols: true,
  exclude_ambiguous: false
});

onMounted(() => {
  generate();
});

const strengthPercent = computed(() => {
  const len = options.value.length;
  const hasLower = options.value.use_lowercase;
  const hasUpper = options.value.use_uppercase;
  const hasDigit = options.value.use_digits;
  const hasSymbol = options.value.use_symbols;

  let score = 0;

  // 长度分数
  if (len >= 8) score += 15;
  if (len >= 12) score += 15;
  if (len >= 16) score += 10;
  if (len >= 20) score += 10;

  // 字符集分数
  if (hasLower) score += 10;
  if (hasUpper) score += 10;
  if (hasDigit) score += 10;
  if (hasSymbol) score += 20;

  return Math.min(100, score);
});

const strengthClass = computed(() => {
  const percent = strengthPercent.value;
  if (percent < 30) return 'strength-weak';
  if (percent < 60) return 'strength-medium';
  if (percent < 80) return 'strength-strong';
  return 'strength-very-strong';
});

const strengthText = computed(() => {
  const percent = strengthPercent.value;
  if (percent < 30) return '弱';
  if (percent < 60) return '中';
  if (percent < 80) return '强';
  return '非常强';
});

async function generate() {
  try {
    const result = await generatePassword(options.value.length, options.value);
    generatedPassword.value = result.password;
  } catch (e) {
    console.error('生成密码失败:', e);
    // 本地生成备用密码
    generatedPassword.value = generateLocalPassword(options.value);
  }
}

function generateLocalPassword(opts: PasswordOptions): string {
  const lowercase = 'abcdefghijklmnopqrstuvwxyz';
  const uppercase = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
  const digits = '0123456789';
  const symbols = '!@#$%^&*()_+-=[]{}|;:,.<>?';
  const ambiguous = 'l1I0O';

  let charset = '';
  if (opts.use_lowercase) charset += lowercase;
  if (opts.use_uppercase) charset += uppercase;
  if (opts.use_digits) charset += digits;
  if (opts.use_symbols) charset += symbols;

  if (!charset) {
    charset = lowercase + digits;
  }

  if (opts.exclude_ambiguous) {
    charset = charset.split('').filter(c => !ambiguous.includes(c)).join('');
  }

  let password = '';
  for (let i = 0; i < opts.length; i++) {
    password += charset.charAt(Math.floor(Math.random() * charset.length));
  }

  return password;
}

async function handleCopy() {
  try {
    await copyToClipboard(generatedPassword.value, 20);
    alert('密码已复制，将在 20 秒后自动清空');
  } catch (e) {
    console.error('复制失败:', e);
  }
}
</script>

<style scoped>
.generator-container {
  display: flex;
  justify-content: center;
  padding: 40px 20px;
  background-color: #08090a;
  min-height: 100vh;
}

.generator-card {
  background: #0f1011;
  border-radius: 12px;
  padding: 32px;
  width: 100%;
  max-width: 500px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.4);
}

.card-header {
  display: flex;
  align-items: center;
  gap: 16px;
  margin-bottom: 32px;
}

.btn-back {
  background: none;
  border: none;
  color: #8b8b8b;
  font-size: 14px;
  cursor: pointer;
  padding: 8px 12px;
  border-radius: 6px;
  transition: all 0.2s;
}

.btn-back:hover {
  background: #1a1b1c;
  color: #ffffff;
}

.card-title {
  font-size: 20px;
  font-weight: 600;
  color: #ffffff;
  margin: 0;
}

.generator-section {
  margin-bottom: 32px;
}

.password-preview {
  background: #1a1b1c;
  border-radius: 10px;
  padding: 20px;
  margin-bottom: 24px;
}

.password-text {
  font-family: 'JetBrains Mono', monospace;
  font-size: 18px;
  color: #5e6ad2;
  word-break: break-all;
  margin-bottom: 16px;
  min-height: 50px;
}

.password-actions {
  display: flex;
  gap: 12px;
}

.btn-copy,
.btn-refresh {
  flex: 1;
  padding: 10px 16px;
  background: #2a2b2c;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-copy:hover,
.btn-refresh:hover {
  background: #3a3b3c;
}

.options-section {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.option-group {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.option-label {
  font-size: 13px;
  font-weight: 500;
  color: #a0a0a0;
}

.range-input {
  width: 100%;
  height: 6px;
  background: #2a2b2c;
  border-radius: 3px;
  outline: none;
  -webkit-appearance: none;
}

.range-input::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 18px;
  height: 18px;
  background: #5e6ad2;
  border-radius: 50%;
  cursor: pointer;
}

.range-labels {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  color: #666;
}

.checkbox-group {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.checkbox-item {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
  color: #a0a0a0;
  cursor: pointer;
}

.checkbox-item input[type="checkbox"] {
  width: 16px;
  height: 16px;
  background: #1a1b1c;
  border: 1px solid #2a2b2c;
  border-radius: 4px;
  cursor: pointer;
}

.checkbox-item input[type="checkbox"]:checked {
  background: #5e6ad2;
  border-color: #5e6ad2;
}

.info-section {
  background: #1a1b1c;
  border-radius: 10px;
  padding: 20px;
}

.info-title {
  font-size: 14px;
  font-weight: 600;
  color: #ffffff;
  margin: 0 0 16px 0;
}

.strength-bar {
  height: 8px;
  background: #2a2b2c;
  border-radius: 4px;
  overflow: hidden;
  margin-bottom: 12px;
}

.strength-fill {
  height: 100%;
  border-radius: 4px;
  transition: width 0.3s ease;
}

.strength-weak {
  background: #ff4d4f;
}

.strength-medium {
  background: #faad14;
}

.strength-strong {
  background: #52c41a;
}

.strength-very-strong {
  background: #5e6ad2;
}

.strength-text {
  font-size: 13px;
  color: #8b8b8b;
  margin: 0;
  text-align: center;
}
</style>
