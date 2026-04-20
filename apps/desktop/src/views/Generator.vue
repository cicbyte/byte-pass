<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  CopyOutlined,
  ReloadOutlined,
  CheckOutlined,
} from "@ant-design/icons-vue";
import { generatePassword, copyToClipboard } from "@/api/vault";
import type { PasswordOptions } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";

const layout = useLayoutStore();

const password = ref("");
const generating = ref(false);
const copied = ref(false);
let copyTimer: ReturnType<typeof setTimeout> | null = null;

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

const strength = computed(() => {
  const len = options.value.length;
  const sets = [
    options.value.use_lowercase,
    options.value.use_uppercase,
    options.value.use_digits,
    options.value.use_symbols,
  ].filter(Boolean).length;

  let score = 0;
  if (len >= 8) score += 20;
  if (len >= 12) score += 15;
  if (len >= 16) score += 10;
  if (len >= 24) score += 10;
  score += sets * 12;

  const percent = Math.min(100, score);
  if (percent < 30) return { text: "弱", color: "#ef4444", percent };
  if (percent < 55) return { text: "中", color: "#f59e0b", percent };
  if (percent < 80) return { text: "强", color: "#22c55e", percent };
  return { text: "非常强", color: "#3b82f6", percent };
});

async function generate() {
  generating.value = true;
  copied.value = false;
  try {
    const result = await generatePassword(options.value.length, options.value);
    password.value = result.password;
  } catch (e) {
    console.error("生成密码失败:", e);
    password.value = generateLocal(options.value);
  } finally {
    generating.value = false;
  }
}

function generateLocal(opts: PasswordOptions): string {
  let cs = "";
  if (opts.use_lowercase) cs += "abcdefghijklmnopqrstuvwxyz";
  if (opts.use_uppercase) cs += "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  if (opts.use_digits) cs += "0123456789";
  if (opts.use_symbols) cs += "!@#$%^&*()_+-=[]{}|;:,.<>?";
  if (!cs) cs = "abcdefghijklmnopqrstuvwxyz0123456789";
  if (opts.exclude_ambiguous) cs = cs.replace(/[l1I0O]/g, "");

  let pw = "";
  const limit = 256 - (256 % cs.length);
  for (let i = 0; i < opts.length; i++) {
    let b: number;
    do { b = crypto.getRandomValues(new Uint8Array(1))[0]; } while (b >= limit);
    pw += cs[b % cs.length];
  }
  return pw;
}

async function handleCopy() {
  try {
    await copyToClipboard(password.value, 20);
    copied.value = true;
    message.success("密码已复制");
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => { copied.value = false; }, 2000);
  } catch {
    message.error("复制失败");
  }
}

const charsets = computed(() => [
  { key: "use_lowercase" as const, label: "小写", sample: "a-z" },
  { key: "use_uppercase" as const, label: "大写", sample: "A-Z" },
  { key: "use_digits" as const, label: "数字", sample: "0-9" },
  { key: "use_symbols" as const, label: "符号", sample: "!@#" },
]);

function toggleCharset(key: keyof PasswordOptions) {
  // 至少保留一个字符集
  const others = charsets.value.filter(c => c.key !== key && options.value[c.key]);
  if (others.length === 0) return;
  (options.value as any)[key] = !(options.value as any)[key];
  generate();
}
</script>

<template>
  <div class="gen-page">
    <div class="gen-container">
      <!-- 密码显示 -->
      <div class="gen-display">
        <div class="gen-password" :class="{ empty: !password }">
          <span v-if="generating" class="gen-placeholder">生成中...</span>
          <span v-else>{{ password }}</span>
        </div>
        <div class="gen-display-actions">
          <button
            class="gen-icon-btn"
            :class="{ copied }"
            @click="handleCopy"
            :disabled="!password"
            title="复制密码"
          >
            <CheckOutlined v-if="copied" />
            <CopyOutlined v-else />
          </button>
          <button
            class="gen-icon-btn"
            @click="generate"
            :disabled="generating"
            title="重新生成"
          >
            <ReloadOutlined :spin="generating" />
          </button>
        </div>
      </div>

      <!-- 强度条 -->
      <div class="gen-strength">
        <div class="gen-strength-bar">
          <div
            class="gen-strength-fill"
            :style="{ width: strength.percent + '%', background: strength.color }"
          />
        </div>
        <span class="gen-strength-text" :style="{ color: strength.color }">
          {{ strength.text }}
        </span>
      </div>

      <!-- 选项 -->
      <div class="gen-options">
        <!-- 长度 -->
        <div class="gen-opt-row">
          <label class="gen-opt-label">长度</label>
          <div class="gen-opt-control">
            <a-slider
              v-model:value="options.length"
              :min="8"
              :max="128"
              :tooltip-formatter="(v: number) => `${v}`"
              @change="generate"
            />
            <span class="gen-length-val">{{ options.length }}</span>
          </div>
        </div>

        <!-- 字符集 -->
        <div class="gen-opt-row">
          <label class="gen-opt-label">字符集</label>
          <div class="gen-charset-group">
            <button
              v-for="cs in charsets"
              :key="cs.key"
              class="gen-charset-btn"
              :class="{ active: options[cs.key] }"
              @click="toggleCharset(cs.key)"
            >
              <span class="gen-charset-label">{{ cs.label }}</span>
              <span class="gen-charset-sample">{{ cs.sample }}</span>
            </button>
          </div>
        </div>

        <!-- 排除易混淆 -->
        <div class="gen-opt-row">
          <label class="gen-opt-label">排除易混淆</label>
          <a-switch
            v-model:checked="options.exclude_ambiguous"
            size="small"
            @change="generate"
          />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.gen-page {
  height: 100%;
  overflow-y: auto;
  display: flex;
  justify-content: center;
  padding: 48px 24px;
}

.gen-container {
  width: 100%;
  max-width: 520px;
  display: flex;
  flex-direction: column;
  gap: 24px;
}

/* ---- 密码显示区 ---- */
.gen-display {
  display: flex;
  align-items: center;
  gap: 12px;
  background: var(--bg-elevated);
  border-radius: 10px;
  padding: 20px 24px;
  min-height: 72px;
}

.gen-password {
  flex: 1;
  min-width: 0;
  font-family: "JetBrains Mono", monospace;
  font-size: 18px;
  font-weight: 500;
  color: var(--text-primary);
  word-break: break-all;
  line-height: 1.5;
  user-select: all;
}
.gen-password.empty {
  color: var(--text-tertiary);
  user-select: none;
}
.gen-placeholder {
  color: var(--text-tertiary);
  font-style: italic;
}

.gen-display-actions {
  display: flex;
  gap: 4px;
  flex-shrink: 0;
}

.gen-icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: none;
  background: var(--bg-input);
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 8px;
  font-size: 15px;
  transition: all 120ms ease;
}
.gen-icon-btn:hover:not(:disabled) {
  background: var(--bg-surface);
  color: var(--text-primary);
}
.gen-icon-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
.gen-icon-btn.copied {
  color: #22c55e;
}

/* ---- 强度条 ---- */
.gen-strength {
  display: flex;
  align-items: center;
  gap: 12px;
}

.gen-strength-bar {
  flex: 1;
  height: 4px;
  background: var(--bg-input);
  border-radius: 2px;
  overflow: hidden;
}

.gen-strength-fill {
  height: 100%;
  border-radius: 2px;
  transition: width 250ms ease, background 250ms ease;
}

.gen-strength-text {
  font-size: 12px;
  font-weight: 600;
  flex-shrink: 0;
  width: 48px;
}

/* ---- 选项区 ---- */
.gen-options {
  display: flex;
  flex-direction: column;
  gap: 20px;
  background: var(--bg-elevated);
  border-radius: 10px;
  padding: 24px;
}

.gen-opt-row {
  display: flex;
  align-items: center;
  gap: 16px;
}

.gen-opt-label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
  width: 80px;
  flex-shrink: 0;
}

.gen-opt-control {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 16px;
}
.gen-opt-control :deep(.ant-slider) {
  flex: 1;
}
.gen-length-val {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  font-family: "JetBrains Mono", monospace;
  width: 36px;
  text-align: right;
  flex-shrink: 0;
}

/* 字符集按钮组 */
.gen-charset-group {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.gen-charset-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 8px 16px;
  border: 1px solid var(--border-base);
  background: transparent;
  border-radius: 8px;
  cursor: pointer;
  transition: all 120ms ease;
}
.gen-charset-btn:hover {
  border-color: var(--text-tertiary);
}
.gen-charset-btn.active {
  border-color: var(--color-primary);
  background: var(--color-primary-bg);
}
.gen-charset-label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
}
.gen-charset-sample {
  font-size: 11px;
  color: var(--text-tertiary);
  font-family: "JetBrains Mono", monospace;
}
</style>
