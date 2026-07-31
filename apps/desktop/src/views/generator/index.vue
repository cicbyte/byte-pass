<script setup lang="ts">
/**
 * 密码生成器（工具页）
 *
 * 支持密码 / 口令两种模式，1Password 风格布局。
 */
import { ref, computed, onMounted, watch } from "vue";
import {
  CopyOutlined,
  ReloadOutlined,
  CheckOutlined,
} from "@ant-design/icons-vue";
import { generatePassword, generatePassphrase, copyToClipboard } from "@/api/vault";
import type { PasswordOptions } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";

const layout = useLayoutStore();

const password = ref("");
const generating = ref(false);
const copied = ref(false);
let copyTimer: ReturnType<typeof setTimeout> | null = null;

const mode = ref<"password" | "passphrase">("password");

const options = ref<PasswordOptions>({
  length: 20,
  use_lowercase: true,
  use_uppercase: true,
  use_digits: true,
  use_symbols: true,
  exclude_ambiguous: false,
});

const wordCount = ref(4);
const separator = ref("-");

const charsets = [
  { key: "use_lowercase" as const, label: "小写字母", sample: "abcdef" },
  { key: "use_uppercase" as const, label: "大写字母", sample: "ABCDEF" },
  { key: "use_digits" as const, label: "数字", sample: "012345" },
  { key: "use_symbols" as const, label: "符号", sample: "!@#$%&" },
];

onMounted(() => {
  layout.setStatusItems([{ key: "view", text: "密码生成器" }]);
  doGenerate();
});

const strength = computed(() => {
  const pwd = password.value;
  if (!pwd) return null;
  let s = 0;
  if (pwd.length >= 8) s++;
  if (pwd.length >= 12) s++;
  if (pwd.length >= 16) s++;
  if (/[a-z]/.test(pwd)) s++;
  if (/[A-Z]/.test(pwd)) s++;
  if (/[0-9]/.test(pwd)) s++;
  if (/[^a-zA-Z0-9]/.test(pwd)) s++;
  if (s <= 2) return { text: "弱", cls: "s-weak", pct: 25 };
  if (s <= 4) return { text: "中", cls: "s-medium", pct: 50 };
  if (s <= 6) return { text: "强", cls: "s-strong", pct: 75 };
  return { text: "非常强", cls: "s-vstrong", pct: 100 };
});

async function doGenerate() {
  generating.value = true;
  copied.value = false;
  try {
    if (mode.value === "passphrase") {
      const res = await generatePassphrase(wordCount.value, separator.value);
      password.value = res.password;
    } else {
      const res = await generatePassword(options.value);
      password.value = res.password;
    }
  } catch (e) {
    console.error("生成失败:", e);
    password.value = "生成失败";
  } finally {
    generating.value = false;
  }
}

function toggleCharset(key: keyof PasswordOptions) {
  const others = charsets.filter((c) => c.key !== key && options.value[c.key]);
  if (others.length === 0) return;
  (options.value as any)[key] = !(options.value as any)[key];
}

async function handleCopy() {
  try {
    await copyToClipboard(password.value, 20);
    copied.value = true;
    message.success("已复制，20 秒后自动清空");
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => { copied.value = false; }, 2000);
  } catch (e) {
    console.error("操作失败:", e);
    message.error("复制失败");
  }
}

watch([() => options.value.length, () => options.value.use_lowercase, () => options.value.use_uppercase,
       () => options.value.use_digits, () => options.value.use_symbols, wordCount, separator], () => {
  doGenerate();
});
</script>

<template>
  <div class="gen-page">
    <div class="gen-container">
      <!-- 模式切换 -->
      <div class="gen-tabs">
        <button class="gen-tab" :class="{ active: mode === 'password' }" @click="mode = 'password'; doGenerate()">密码</button>
        <button class="gen-tab" :class="{ active: mode === 'passphrase' }" @click="mode = 'passphrase'; doGenerate()">口令</button>
      </div>

      <!-- 密码展示 -->
      <div class="gen-display">
        <div class="gen-pw" :class="{ empty: !password }">
          <span v-if="generating" class="gen-placeholder">生成中...</span>
          <span v-else>{{ password }}</span>
        </div>
        <div class="gen-ops">
          <button class="gen-btn" :class="{ copied }" @click="handleCopy" :disabled="!password" title="复制">
            <CheckOutlined v-if="copied" /><CopyOutlined v-else />
          </button>
          <button class="gen-btn" @click="doGenerate" :disabled="generating" title="刷新">
            <ReloadOutlined :spin="generating" />
          </button>
        </div>
      </div>

      <!-- 强度条 -->
      <div class="gen-strength" v-if="strength">
        <div class="gen-bar"><div class="gen-fill" :class="strength.cls" :style="{ width: strength.pct + '%' }" /></div>
        <span class="gen-label" :class="strength.cls">{{ strength.text }}</span>
      </div>

      <!-- 选项 -->
      <div class="gen-opts">
        <template v-if="mode === 'password'">
          <div class="opt-row">
            <span class="opt-label">长度</span>
            <a-slider v-model:value="options.length" :min="8" :max="64" class="opt-slider" />
            <span class="opt-val">{{ options.length }}</span>
          </div>
          <div class="opt-row">
            <span class="opt-label">包含</span>
            <div class="opt-chips">
              <button
                v-for="cs in charsets" :key="cs.key"
                class="opt-chip" :class="{ active: options[cs.key] }"
                @click="toggleCharset(cs.key)"
              >
                <span class="chip-label">{{ cs.label }}</span>
                <span class="chip-sample">{{ cs.sample }}</span>
              </button>
            </div>
          </div>
        </template>
        <template v-else>
          <div class="opt-row">
            <span class="opt-label">词数</span>
            <a-slider v-model:value="wordCount" :min="3" :max="8" class="opt-slider" />
            <span class="opt-val">{{ wordCount }}</span>
          </div>
          <div class="opt-row">
            <span class="opt-label">分隔符</span>
            <a-radio-group v-model:value="separator" size="small">
              <a-radio-button value="-">连字符 -</a-radio-button>
              <a-radio-button value=".">句号 .</a-radio-button>
              <a-radio-button value="_">下划线 _</a-radio-button>
              <a-radio-button value=" ">空格</a-radio-button>
            </a-radio-group>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.gen-page { height: 100%; overflow-y: auto; display: flex; justify-content: center; padding: 48px 24px; }
.gen-container { width: 100%; max-width: 520px; display: flex; flex-direction: column; gap: 0; background: var(--bg-elevated); border-radius: 12px; overflow: hidden; border: 1px solid var(--border-base); }

/* tabs */
.gen-tabs { display: flex; border-bottom: 1px solid var(--border-light); }
.gen-tab {
  flex: 1; padding: 12px; border: none; background: none;
  font-size: 13px; font-weight: 500; color: var(--text-tertiary); cursor: pointer;
  border-bottom: 2px solid transparent; transition: all 120ms;
}
.gen-tab.active { color: var(--color-primary); border-bottom-color: var(--color-primary); font-weight: 600; }
.gen-tab:hover:not(.active) { color: var(--text-primary); }

/* 展示区 */
.gen-display { display: flex; align-items: center; gap: 12px; padding: 28px 24px 16px; }
.gen-pw {
  flex: 1; min-width: 0;
  font-family: "JetBrains Mono", monospace; font-size: 20px; font-weight: 600;
  color: var(--text-primary); word-break: break-all; line-height: 1.5;
  letter-spacing: 0.5px; user-select: all;
}
.gen-pw.empty { color: var(--text-tertiary); user-select: none; }
.gen-placeholder { color: var(--text-tertiary); font-style: italic; font-size: 16px; }
.gen-ops { display: flex; gap: 4px; flex-shrink: 0; }
.gen-btn {
  display: flex; align-items: center; justify-content: center;
  width: 36px; height: 36px; border: 1px solid var(--border-base);
  background: var(--bg-surface); color: var(--text-secondary);
  cursor: pointer; border-radius: 8px; font-size: 15px; transition: all 120ms;
}
.gen-btn:hover:not(:disabled) { border-color: var(--color-primary-border); color: var(--color-primary); }
.gen-btn:disabled { opacity: 0.4; cursor: not-allowed; }
.gen-btn.copied { color: var(--color-success); border-color: var(--color-success); }

/* 强度条 */
.gen-strength { display: flex; align-items: center; gap: 8px; padding: 0 24px 16px; }
.gen-bar { flex: 1; height: 4px; background: var(--bg-input); border-radius: 2px; overflow: hidden; }
.gen-fill { height: 100%; border-radius: 2px; transition: width 0.3s, background 0.3s; }
.gen-fill.s-weak { background: var(--color-danger); }
.gen-fill.s-medium { background: var(--color-warning); }
.gen-fill.s-strong { background: var(--color-success); }
.gen-fill.s-vstrong { background: var(--color-primary); }
.gen-label { font-size: 12px; font-weight: 600; flex-shrink: 0; width: 48px; }
.gen-label.s-weak { color: var(--color-danger); }
.gen-label.s-medium { color: var(--color-warning); }
.gen-label.s-strong { color: var(--color-success); }
.gen-label.s-vstrong { color: var(--color-primary); }

/* 选项 */
.gen-opts { display: flex; flex-direction: column; gap: 16px; padding: 20px 24px; border-top: 1px solid var(--border-light); }
.opt-row { display: flex; align-items: center; gap: 12px; }
.opt-label { font-size: 13px; color: var(--text-secondary); width: 56px; flex-shrink: 0; }
.opt-slider { flex: 1; }
.opt-val { font-size: 14px; font-weight: 600; color: var(--text-primary); font-family: "JetBrains Mono", monospace; width: 28px; text-align: right; flex-shrink: 0; }
.opt-chips { display: flex; gap: 8px; flex-wrap: wrap; }
.opt-chip {
  display: flex; flex-direction: column; align-items: center; gap: 2px;
  padding: 8px 14px; border: 1px solid var(--border-base); border-radius: 8px;
  background: transparent; cursor: pointer; transition: all 120ms;
}
.opt-chip:hover { border-color: var(--text-tertiary); }
.opt-chip.active { border-color: var(--color-primary); background: var(--color-primary-bg); }
.chip-label { font-size: 12px; font-weight: 500; color: var(--text-primary); }
.chip-sample { font-size: 10px; color: var(--text-tertiary); font-family: "JetBrains Mono", monospace; }
</style>
