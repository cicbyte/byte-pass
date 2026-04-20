<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  CopyOutlined,
  ReloadOutlined,
} from "@ant-design/icons-vue";
import { generatePassword, copyToClipboard } from "@/api/vault";
import type { PasswordOptions } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";

const layout = useLayoutStore();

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
  layout.setStatusItems([{ key: "view", text: "密码生成器" }]);
  generate();
});

const strengthPercent = computed(() => {
  const len = options.value.length;
  const hasLower = options.value.use_lowercase;
  const hasUpper = options.value.use_uppercase;
  const hasDigit = options.value.use_digits;
  const hasSymbol = options.value.use_symbols;

  let score = 0;
  if (len >= 8) score += 15;
  if (len >= 12) score += 15;
  if (len >= 16) score += 10;
  if (len >= 20) score += 10;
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
  const csLen = charset.length;
  const limit = 256 - (256 % csLen);
  for (let i = 0; i < opts.length; i++) {
    // 拒绝采样消除模偏差，使用密码学安全随机
    let b: number;
    do {
      b = crypto.getRandomValues(new Uint8Array(1))[0];
    } while (b >= limit);
    password += charset.charAt(b % csLen);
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
  <div class="generator-view">
    <!-- 左侧选项栏 -->
    <aside class="generator-sider">
      <div class="sider-title">生成选项</div>

      <div class="option-section">
        <div class="option-label">密码长度: {{ options.length }}</div>
        <a-slider
          v-model:value="options.length"
          :min="8"
          :max="128"
          :marks="{ 8: '8', 20: '20', 64: '64', 128: '128' }"
          @change="generate"
        />
      </div>

      <div class="option-section">
        <div class="option-label">字符集</div>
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
      </div>

      <div class="option-section">
        <a-checkbox
          v-model:checked="options.exclude_ambiguous"
          @change="generate"
        >
          排除易混淆字符
        </a-checkbox>
      </div>
    </aside>

    <!-- 右侧内容区 -->
    <main class="generator-content">
      <!-- 密码预览 -->
      <div class="password-section">
        <div class="password-preview">
          <a-spin :spinning="generating">
            <div class="password-text">{{ generatedPassword }}</div>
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
            复制密码
          </a-button>
          <a-button size="large" @click="generate" :loading="generating">
            <template #icon><ReloadOutlined /></template>
            刷新
          </a-button>
        </div>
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
    </main>
  </div>
</template>

<style scoped>
.generator-view {
  display: flex;
  height: 100%;
  overflow: hidden;
  background: var(--bg-base);
}

/* 左侧选项栏 */
.generator-sider {
  display: flex;
  flex-direction: column;
  min-width: 280px;
  width: 280px;
  border-right: 1px solid var(--border-light);
  padding: var(--spacing-lg);
  user-select: none;
  flex-shrink: 0;
  background: var(--bg-surface);
  overflow-y: auto;
}

.sider-title {
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-tertiary);
  margin-bottom: var(--spacing-lg);
}

.option-section {
  margin-bottom: var(--spacing-xl);
}

.option-label {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: var(--spacing-sm);
}

/* 右侧内容区 */
.generator-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  padding: var(--spacing-xl);
}

.password-section {
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: var(--spacing-xl);
}

.password-preview {
  background: var(--bg-elevated);
  border-radius: var(--radius-lg);
  padding: var(--spacing-2xl);
  width: 100%;
  max-width: 600px;
  min-height: 120px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--border-base);
}

.password-text {
  font-family: "JetBrains Mono", monospace;
  font-size: 20px;
  color: var(--color-primary);
  word-break: break-all;
  text-align: center;
  line-height: 1.5;
}

.password-actions {
  display: flex;
  gap: var(--spacing-md);
}

.strength-section {
  background: var(--bg-elevated);
  border-radius: var(--radius-md);
  padding: var(--spacing-lg);
  max-width: 600px;
  width: 100%;
  margin-top: auto;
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
