<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  ArrowLeftOutlined,
  CopyOutlined,
  ReloadOutlined,
} from "@ant-design/icons-vue";
import { generatePassword, copyToClipboard } from "@/api/vault";
import type { PasswordOptions } from "@/api/vault";
import { message } from "ant-design-vue";

const router = useRouter();

const generatedPassword = ref("");
const generating = ref(false);

const options = ref<PasswordOptions>({
  length: 20,
  use_lowercase: true,
  use_uppercase: true,
  use_digits: true,
  use_symbols: true,
  exclude_ambiguous: false,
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

const strengthStatus = computed(() => {
  const percent = strengthPercent.value;
  if (percent < 30) return { text: "弱", color: "exception" };
  if (percent < 60) return { text: "中", color: "normal" };
  if (percent < 80) return { text: "强", color: "active" };
  return { text: "非常强", color: "success" };
});

async function generate() {
  generating.value = true;
  try {
    const result = await generatePassword(options.value.length, options.value);
    generatedPassword.value = result.password;
  } catch (e) {
    console.error("生成密码失败:", e);
    // 本地生成备用密码
    generatedPassword.value = generateLocalPassword(options.value);
  } finally {
    generating.value = false;
  }
}

function generateLocalPassword(opts: PasswordOptions): string {
  const lowercase = "abcdefghijklmnopqrstuvwxyz";
  const uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  const digits = "0123456789";
  const symbols = "!@#$%^&*()_+-=[]{}|;:,.<>?";
  const ambiguous = "l1I0O";

  let charset = "";
  if (opts.use_lowercase) charset += lowercase;
  if (opts.use_uppercase) charset += uppercase;
  if (opts.use_digits) charset += digits;
  if (opts.use_symbols) charset += symbols;

  if (!charset) {
    charset = lowercase + digits;
  }

  if (opts.exclude_ambiguous) {
    charset = charset
      .split("")
      .filter((c) => !ambiguous.includes(c))
      .join("");
  }

  let password = "";
  for (let i = 0; i < opts.length; i++) {
    password += charset.charAt(Math.floor(Math.random() * charset.length));
  }

  return password;
}

async function handleCopy() {
  try {
    await copyToClipboard(generatedPassword.value, 20);
    message.success("密码已复制，将在 20 秒后自动清空");
  } catch (e) {
    message.error("复制失败");
  }
}
</script>

<template>
  <div class="generator-container">
    <div class="generator-card">
      <div class="card-header">
        <a-button type="text" @click="router.push('/list')">
          <template #icon><ArrowLeftOutlined /></template>
          返回
        </a-button>
        <h1 class="card-title">密码生成器</h1>
      </div>

      <!-- 密码预览 -->
      <div class="password-preview">
        <div class="password-text">
          <a-spin :spinning="generating">
            <span class="password-value">{{ generatedPassword }}</span>
          </a-spin>
        </div>
        <div class="password-actions">
          <a-button
            type="primary"
            size="large"
            @click="handleCopy"
            :disabled="!generatedPassword"
          >
            <template #icon><CopyOutlined /></template>
            复制
          </a-button>
          <a-button size="large" @click="generate" :loading="generating">
            <template #icon><ReloadOutlined /></template>
            刷新
          </a-button>
        </div>
      </div>

      <!-- 选项 -->
      <div class="options-section">
        <a-form layout="vertical">
          <a-form-item label="密码长度">
            <a-slider
              v-model:value="options.length"
              :min="8"
              :max="128"
              :marks="{ 8: '8', 20: '20', 64: '64', 128: '128' }"
              @change="generate"
            />
          </a-form-item>

          <a-form-item label="字符集">
            <a-space direction="vertical" :size="12">
              <a-checkbox
                v-model:checked="options.use_lowercase"
                @change="generate"
              >
                小写字母 (a-z)
              </a-checkbox>
              <a-checkbox
                v-model:checked="options.use_uppercase"
                @change="generate"
              >
                大写字母 (A-Z)
              </a-checkbox>
              <a-checkbox
                v-model:checked="options.use_digits"
                @change="generate"
              >
                数字 (0-9)
              </a-checkbox>
              <a-checkbox
                v-model:checked="options.use_symbols"
                @change="generate"
              >
                符号 (!@#$...)
              </a-checkbox>
            </a-space>
          </a-form-item>

          <a-form-item>
            <a-checkbox
              v-model:checked="options.exclude_ambiguous"
              @change="generate"
            >
              排除易混淆字符 (l, 1, I, 0, O)
            </a-checkbox>
          </a-form-item>
        </a-form>
      </div>

      <!-- 密码强度 -->
      <div class="strength-section">
        <h3 class="strength-title">密码强度</h3>
        <a-progress
          :percent="strengthPercent"
          :status="strengthStatus.color"
          :show-info="false"
        />
        <p class="strength-text">{{ strengthStatus.text }}</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.generator-container {
  display: flex;
  flex-direction: column;
  padding: var(--spacing-xl);
  background: var(--bg-content);
  height: 100%;
  overflow: hidden;
}

.generator-card {
  background: var(--bg-elevated);
  border-radius: var(--radius-lg);
  padding: var(--spacing-2xl);
  width: 100%;
  max-width: 800px;
  box-shadow: var(--shadow-lg);
  border: 1px solid var(--border-base);
  overflow-y: auto;
  flex: 1;
}

.card-header {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  margin-bottom: var(--spacing-xl);
}

.card-title {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0;
}

.password-preview {
  background: var(--bg-input);
  border-radius: var(--radius-md);
  padding: var(--spacing-xl);
  margin-bottom: var(--spacing-xl);
}

.password-text {
  margin-bottom: var(--spacing-lg);
  min-height: 50px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.password-value {
  font-family: "JetBrains Mono", monospace;
  font-size: 18px;
  color: var(--color-primary);
  word-break: break-all;
  text-align: center;
}

.password-actions {
  display: flex;
  gap: var(--spacing-md);
}

.password-actions .ant-btn {
  flex: 1;
}

.options-section {
  margin-bottom: var(--spacing-xl);
}

.strength-section {
  background: var(--bg-input);
  border-radius: var(--radius-md);
  padding: var(--spacing-xl);
}

.strength-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 var(--spacing-md) 0;
}

.strength-text {
  font-size: 13px;
  color: var(--text-secondary);
  margin: var(--spacing-sm) 0 0 0;
  text-align: center;
}
</style>
