<script setup lang="ts">
/**
 * 快捷键设置分区
 *
 * 允许用户自定义全局快捷键
 */
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getConfig, updateConfig } from "@/api/vault";
import type { Shortcuts } from "@/api/vault";
import { message } from "ant-design-vue";
import {
  SearchOutlined,
  PlusOutlined,
  LockOutlined,
  SwapOutlined,
} from "@ant-design/icons-vue";

const loading = ref(false);
const recording = ref<string | null>(null);

const shortcuts = ref<Shortcuts>({
  quick_search: "Ctrl+Alt+Space",
  quick_add: "Ctrl+Alt+N",
  lock: "Ctrl+Alt+L",
  toggle_window: "Ctrl+Alt+M",
});

// 快捷键显示名称映射
const shortcutLabels: Record<keyof Shortcuts, { label: string; desc: string; icon: any }> = {
  quick_search: { label: "快速搜索", desc: "呼出快速搜索窗口", icon: SearchOutlined },
  quick_add: { label: "快速添加", desc: "呼出快速添加窗口", icon: PlusOutlined },
  lock: { label: "锁定保险库", desc: "快速锁定当前保险库", icon: LockOutlined },
  toggle_window: { label: "显示/隐藏窗口", desc: "切换主窗口显示状态", icon: SwapOutlined },
};

onMounted(async () => {
  await loadConfig();
});

async function loadConfig() {
  try {
    const result = await getConfig();
    if (result.config.shortcuts) {
      shortcuts.value = { ...shortcuts.value, ...result.config.shortcuts };
    }
  } catch (e) {
    console.error("加载配置失败:", e);
  }
}

async function handleSave() {
  loading.value = true;
  try {
    const configResult = await getConfig();
    const config = { ...configResult.config, shortcuts: shortcuts.value };
    const result = await updateConfig(config);
    if (result.success) {
      // 通知后端重新加载快捷键
      await invoke("reload_shortcuts");
      message.success("快捷键设置已保存");
    } else {
      message.error("保存失败");
    }
  } catch (e) {
    message.error("保存失败");
  } finally {
    loading.value = false;
  }
}

// 开始录制快捷键
function startRecording(key: keyof Shortcuts) {
  recording.value = key;
}

// 处理键盘事件
function handleKeydown(e: KeyboardEvent, key: keyof Shortcuts) {
  if (recording.value !== key) return;

  e.preventDefault();
  e.stopPropagation();

  // 忽略单独的修饰键
  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) {
    return;
  }

  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");

  // 格式化按键名称
  let keyName = e.key;
  if (keyName === " ") keyName = "Space";
  else if (keyName === "Escape") keyName = "Esc";
  else if (keyName === "ArrowUp") keyName = "Up";
  else if (keyName === "ArrowDown") keyName = "Down";
  else if (keyName === "ArrowLeft") keyName = "Left";
  else if (keyName === "ArrowRight") keyName = "Right";
  else if (keyName.length === 1) keyName = keyName.toUpperCase();

  parts.push(keyName);

  shortcuts.value[key] = parts.join("+");
  recording.value = null;
}

// 重置为默认值
function resetToDefault() {
  shortcuts.value = {
    quick_search: "Ctrl+Alt+Space",
    quick_add: "Ctrl+Alt+N",
    lock: "Ctrl+Alt+L",
    toggle_window: "Ctrl+Alt+M",
  };
}

// 检查快捷键是否有冲突
function hasConflict(key: keyof Shortcuts): boolean {
  const value = shortcuts.value[key];
  return Object.entries(shortcuts.value).some(
    ([k, v]) => k !== key && v === value
  );
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">快捷键设置</h2>
    <p class="pane-desc">自定义全局快捷键，修改后需重启应用生效</p>

    <div class="shortcuts-section">
      <div
        v-for="(config, key) in shortcutLabels"
        :key="key"
        class="shortcut-item"
        :class="{ recording: recording === key, conflict: hasConflict(key as keyof Shortcuts) }"
      >
        <div class="shortcut-info">
          <div class="shortcut-icon">
            <component :is="config.icon" />
          </div>
          <div class="shortcut-text">
            <div class="shortcut-label">{{ config.label }}</div>
            <div class="shortcut-desc">{{ config.desc }}</div>
          </div>
        </div>
        <div class="shortcut-control">
          <div
            class="shortcut-input"
            :class="{ active: recording === key }"
            @click="startRecording(key as keyof Shortcuts)"
            @keydown="(e) => handleKeydown(e, key as keyof Shortcuts)"
            tabindex="0"
          >
            <template v-if="recording === key">
              <span class="recording-hint">按下快捷键...</span>
            </template>
            <template v-else>
              <kbd v-for="(part, i) in shortcuts[key as keyof Shortcuts].split('+')" :key="i">
                {{ part }}
              </kbd>
            </template>
          </div>
          <div v-if="hasConflict(key as keyof Shortcuts)" class="conflict-warning">
            快捷键冲突
          </div>
        </div>
      </div>
    </div>

    <div class="shortcuts-actions">
      <a-button @click="resetToDefault">
        恢复默认
      </a-button>
      <a-button type="primary" :loading="loading" @click="handleSave">
        保存设置
      </a-button>
    </div>
  </section>
</template>

<style scoped>
.pane-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  margin-bottom: var(--spacing-md);
}

.shortcuts-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.shortcut-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-light);
  border-radius: 8px;
  transition: all 0.2s ease;
}

.shortcut-item:hover {
  border-color: var(--border-base);
}

.shortcut-item.recording {
  border-color: var(--color-primary);
  background: var(--color-primary-bg);
}

.shortcut-item.conflict {
  border-color: #ef4444;
}

.shortcut-info {
  display: flex;
  align-items: center;
  gap: 12px;
}

.shortcut-icon {
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--bg-surface);
  border-radius: 8px;
  color: var(--color-primary);
  font-size: 16px;
}

.shortcut-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.shortcut-label {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.shortcut-desc {
  font-size: 12px;
  color: var(--text-tertiary);
}

.shortcut-control {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
}

.shortcut-input {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 8px 12px;
  background: var(--bg-surface);
  border: 1px solid var(--border-light);
  border-radius: 6px;
  cursor: pointer;
  outline: none;
  min-width: 160px;
  justify-content: center;
  transition: all 0.2s ease;
}

.shortcut-input:hover {
  border-color: var(--color-primary);
}

.shortcut-input.active {
  border-color: var(--color-primary);
  background: var(--color-primary-bg);
}

.recording-hint {
  font-size: 13px;
  color: var(--color-primary);
  animation: blink 1s infinite;
}

@keyframes blink {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.5; }
}

.conflict-warning {
  font-size: 12px;
  color: #ef4444;
}

.shortcuts-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 24px;
}

/* 键盘按键样式 */
kbd {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 24px;
  height: 24px;
  padding: 0 8px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-light);
  border-radius: 4px;
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  font-size: 12px;
  color: var(--text-primary);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.1);
}
</style>
