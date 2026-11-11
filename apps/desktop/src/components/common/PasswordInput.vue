<script setup lang="ts">
/**
 * 密码输入框 + 生成器弹窗（1Password 风格）
 *
 * 点击闪电图标打开大弹窗，支持密码/口令两种模式，
 * 大字体展示、强度条、复制、重新生成。
 */
import { ref, computed, watch } from "vue";
import {
  ThunderboltOutlined,
  ReloadOutlined,
  CopyOutlined,
  CheckOutlined,
} from "@ant-design/icons-vue";
import { generatePassword } from "@/api/vault";
import type { PasswordOptions } from "@/api/vault";

const props = withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    size?: "small" | "middle" | "large";
  }>(),
  { placeholder: "密码", size: "large" }
);

const emit = defineEmits<{ (e: "update:modelValue", v: string): void }>();

const modalOpen = ref(false);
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

// 字符集选项
const charsets = [
  { key: "use_lowercase" as const, label: "小写", sample: "a-z" },
  { key: "use_uppercase" as const, label: "大写", sample: "A-Z" },
  { key: "use_digits" as const, label: "数字", sample: "0-9" },
  { key: "use_symbols" as const, label: "符号", sample: "!@#" },
];

function toggleCharset(key: keyof PasswordOptions) {
  const others = charsets.filter((c) => c.key !== key && options.value[c.key]);
  if (others.length === 0) return;
  (options.value as any)[key] = !(options.value as any)[key];
}

const generated = ref("");

function openModal() {
  generated.value = props.modelValue || "";
  modalOpen.value = true;
  if (!generated.value) doGenerate();
}

async function doGenerate() {
  generating.value = true;
  copied.value = false;
  try {
    const res = await generatePassword(options.value);
    generated.value = res.password;
    emit("update:modelValue", res.password);
  } catch (e) {
    console.error("操作失败:", e);
    let cs = "";
    if (options.value.use_lowercase) cs += "abcdefghijklmnopqrstuvwxyz";
    if (options.value.use_uppercase) cs += "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    if (options.value.use_digits) cs += "0123456789";
    if (options.value.use_symbols) cs += "!@#$%^&*()_+-=[]{}|;:,.<>?";
    if (!cs) cs = "abcdefghijklmnopqrstuvwxyz0123456789";
    let pw = "";
    const limit = 256 - (256 % cs.length);
    for (let i = 0; i < options.value.length; i++) {
      let b: number;
      do { b = crypto.getRandomValues(new Uint8Array(1))[0]; } while (b >= limit);
      pw += cs[b % cs.length];
    }
    generated.value = pw;
    emit("update:modelValue", pw);
  } finally {
    generating.value = false;
  }
}

function onGeneratedInput(e: Event) {
  const val = (e.target as HTMLTextAreaElement).value;
  generated.value = val;
  emit("update:modelValue", val);
}

async function handleCopy() {
  try {
    await navigator.clipboard.writeText(generated.value);
    copied.value = true;
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => { copied.value = false; }, 2000);
  } catch (e) {
    console.error("操作失败:", e); /* ignore */ }
}

function handleApply() {
  modalOpen.value = false;
}

const strength = computed(() => {
  const pwd = props.modelValue;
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

watch(() => options.value.length, () => { if (modalOpen.value) doGenerate(); });
watch(() => options.value.use_lowercase, () => { if (modalOpen.value) doGenerate(); });
watch(() => options.value.use_uppercase, () => { if (modalOpen.value) doGenerate(); });
watch(() => options.value.use_digits, () => { if (modalOpen.value) doGenerate(); });
watch(() => options.value.use_symbols, () => { if (modalOpen.value) doGenerate(); });
</script>

<template>
  <div class="pi-wrap">
    <a-input-password
      :value="modelValue"
      @update:value="emit('update:modelValue', $event)"
      :placeholder="placeholder"
      :size="size"
    >
      <template #addonAfter>
        <slot name="extra-buttons" />
        <a-button type="text" size="small" @click="openModal" title="密码生成器">
          <template #icon><ThunderboltOutlined /></template>
        </a-button>
      </template>
    </a-input-password>

    <!-- 强度条 -->
    <div v-if="modelValue && strength" class="pi-strength">
      <div class="pi-bar"><div class="pi-fill" :class="strength.cls" :style="{ width: strength.pct + '%' }" /></div>
      <span class="pi-label" :class="strength.cls">{{ strength.text }}</span>
    </div>

    <!-- 生成器弹窗 -->
    <a-modal
      v-model:open="modalOpen"
      title="密码生成器"
      :footer="null"
      :width="520"
      :body-style="{ padding: '0' }"
      @ok="handleApply"
    >
      <div class="gen">
        <!-- 密码展示（可编辑） -->
        <div class="gen-display">
          <textarea
            class="gen-pw-input"
            :value="generated"
            @input="onGeneratedInput"
            placeholder="密码"
            rows="2"
            spellcheck="false"
          />
          <div class="gen-display-ops">
            <button class="gen-icon-btn" :class="{ copied }" @click="handleCopy" :disabled="!generated" title="复制">
              <CheckOutlined v-if="copied" /><CopyOutlined v-else />
            </button>
            <button class="gen-icon-btn" @click="doGenerate" :disabled="generating" title="重新生成">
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
          <div class="opt-row">
            <span class="opt-label">长度</span>
            <a-slider v-model:value="options.length" :min="8" :max="64" class="opt-slider" />
            <span class="opt-val">{{ options.length }}</span>
          </div>
          <div class="opt-row">
            <span class="opt-label">包含</span>
            <div class="opt-toggles">
              <button
                v-for="cs in charsets" :key="cs.key"
                class="opt-toggle" :class="{ active: options[cs.key] }"
                @click="toggleCharset(cs.key)"
              >
                <span class="opt-toggle-label">{{ cs.label }}</span>
                <span class="opt-toggle-sample">{{ cs.sample }}</span>
              </button>
            </div>
          </div>
        </div>

        <!-- 底部操作 -->
        <div class="gen-footer">
          <a-button @click="modalOpen = false">取消</a-button>
          <a-button type="primary" @click="handleApply" :disabled="!generated">使用此密码</a-button>
        </div>
      </div>
    </a-modal>
  </div>
</template>

<style scoped>
.pi-wrap { display: flex; flex-direction: column; gap: 6px; }

/* 输入框下方强度条 */
.pi-strength { display: flex; align-items: center; gap: 8px; }
.pi-bar { flex: 1; height: 3px; background: var(--bg-input); border-radius: 2px; overflow: hidden; }
.pi-fill { height: 100%; border-radius: 2px; transition: width 0.3s, background 0.3s; }
.pi-fill.s-weak { background: var(--color-danger); }
.pi-fill.s-medium { background: var(--color-warning); }
.pi-fill.s-strong { background: var(--color-success); }
.pi-fill.s-vstrong { background: var(--color-primary); }
.pi-label { font-size: 11px; font-weight: 500; flex-shrink: 0; width: 40px; }
.pi-label.s-weak { color: var(--color-danger); }
.pi-label.s-medium { color: var(--color-warning); }
.pi-label.s-strong { color: var(--color-success); }
.pi-label.s-vstrong { color: var(--color-primary); }

/* ===== 弹窗内部 ===== */
.gen { display: flex; flex-direction: column; }

/* 密码展示区 */
.gen-display {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 24px 24px 16px;
}
.gen-pw-input {
  flex: 1;
  min-width: 0;
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  font-size: 18px;
  font-weight: 600;
  color: var(--text-primary);
  line-height: 1.5;
  letter-spacing: 0.5px;
  background: none;
  border: none;
  outline: none;
  resize: none;
  padding: 4px 0;
  user-select: all;
}
.gen-pw-input::placeholder {
  color: var(--text-tertiary);
  font-weight: 400;
}
.gen-display-ops { display: flex; gap: 4px; flex-shrink: 0; }
.gen-icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: 1px solid var(--border-base);
  background: var(--bg-surface);
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 8px;
  font-size: 15px;
  transition: all 120ms;
}
.gen-icon-btn:hover:not(:disabled) { border-color: var(--color-primary-border); color: var(--color-primary); }
.gen-icon-btn:disabled { opacity: 0.4; cursor: not-allowed; }
.gen-icon-btn.copied { color: var(--color-success); border-color: var(--color-success); }

/* 强度条 */
.gen-strength {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 24px 16px;
}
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

/* 选项区 */
.gen-opts {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 16px 24px;
  background: var(--bg-surface);
  border-top: 1px solid var(--border-light);
}
.opt-row { display: flex; align-items: center; gap: 12px; }
.opt-label {
  font-size: 13px;
  color: var(--text-secondary);
  width: 56px;
  flex-shrink: 0;
}
.opt-slider { flex: 1; }
.opt-val {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  width: 28px;
  text-align: right;
  flex-shrink: 0;
}

.opt-toggles {
  display: flex;
  gap: 6px;
  flex: 1;
  min-width: 0;
}
.opt-toggle {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1px;
  padding: 7px 6px;
  border: 1px solid var(--border-base);
  border-radius: 6px;
  background: transparent;
  cursor: pointer;
  transition: all 120ms;
}
.opt-toggle:hover { border-color: var(--text-tertiary); }
.opt-toggle.active {
  border-color: var(--color-primary);
  background: var(--color-primary-bg);
}
.opt-toggle-label {
  font-size: 12px;
  font-weight: 500;
  color: var(--text-primary);
}
.opt-toggle.active .opt-toggle-label { color: var(--color-primary); }
.opt-toggle-sample {
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  font-size: 10px;
  color: var(--text-tertiary);
}

/* 底部 */
.gen-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 16px 24px;
  border-top: 1px solid var(--border-light);
}
</style>
