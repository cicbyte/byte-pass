<script setup lang="ts">
/**
 * 偏好分区（设置 → 偏好）— byte-pass 密码管理器
 *
 * 安全设置：自动锁定时间、剪贴板清空时间、关闭时隐藏到托盘
 */
import { ref, onMounted } from "vue";
import { getConfig, updateConfig } from "@/api/vault";
import type { Config } from "@/api/vault";
import { message } from "ant-design-vue";

const loading = ref(false);

const config = ref<Config>({
  auto_lock_minutes: 5,
  clipboard_clear_seconds: 20,
  theme: "dark",
  language: "zh",
  hide_to_tray: true,
  shortcuts: {
    quick_search: "Alt+Space",
    quick_add: "Alt+N",
    lock: "Ctrl+Shift+L",
    toggle_window: "Ctrl+Shift+Space",
  },
});

onMounted(async () => {
  await loadConfig();
});

async function loadConfig() {
  try {
    const result = await getConfig();
    config.value = result.config;
  } catch (e) {
    console.error("加载配置失败:", e);
  }
}

async function handleSave() {
  loading.value = true;
  try {
    const result = await updateConfig(config.value);
    if (result.success) {
      message.success("设置已保存");
    } else {
      message.error("保存失败");
    }
  } catch (e) {
    message.error("保存失败");
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">安全偏好</h2>

    <div class="pref-section">
      <div class="pref-item">
        <div class="pref-info">
          <div class="pref-label">自动锁定时间</div>
          <div class="pref-desc">闲置多长时间后自动锁定 vault</div>
        </div>
        <div class="pref-control">
          <a-select v-model:value="config.auto_lock_minutes" style="width: 120px">
            <a-select-option :value="0">禁用</a-select-option>
            <a-select-option :value="1">1 分钟</a-select-option>
            <a-select-option :value="5">5 分钟</a-select-option>
            <a-select-option :value="10">10 分钟</a-select-option>
            <a-select-option :value="15">15 分钟</a-select-option>
            <a-select-option :value="30">30 分钟</a-select-option>
            <a-select-option :value="60">1 小时</a-select-option>
          </a-select>
        </div>
      </div>

      <div class="pref-item">
        <div class="pref-info">
          <div class="pref-label">剪贴板清空时间</div>
          <div class="pref-desc">复制密码后多长时间自动清空剪贴板</div>
        </div>
        <div class="pref-control">
          <a-select v-model:value="config.clipboard_clear_seconds" style="width: 120px">
            <a-select-option :value="10">10 秒</a-select-option>
            <a-select-option :value="20">20 秒</a-select-option>
            <a-select-option :value="30">30 秒</a-select-option>
            <a-select-option :value="60">1 分钟</a-select-option>
            <a-select-option :value="120">2 分钟</a-select-option>
          </a-select>
        </div>
      </div>

      <div class="pref-item">
        <div class="pref-info">
          <div class="pref-label">关闭时隐藏到托盘</div>
          <div class="pref-desc">关闭窗口时应用最小化到系统托盘而不是退出</div>
        </div>
        <div class="pref-control">
          <a-switch v-model:checked="config.hide_to_tray" />
        </div>
      </div>
    </div>

    <div class="pref-actions">
      <a-button type="primary" :loading="loading" @click="handleSave">
        保存设置
      </a-button>
    </div>
  </section>
</template>

<style scoped>
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}

.pref-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.pref-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 0;
  border-bottom: 1px solid var(--border-light);
}

.pref-item:last-child {
  border-bottom: none;
}

.pref-info {
  flex: 1;
}

.pref-label {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  margin-bottom: 4px;
}

.pref-desc {
  font-size: 12px;
  color: var(--text-tertiary);
}

.pref-control {
  margin-left: 16px;
}

.pref-actions {
  margin-top: 24px;
}
</style>
