<script setup lang="ts">
/**
 * 外观分区（设置 → 外观）— byte-pass 密码管理器
 *
 * 主题设置：主题模式、主题色
 */
import { useThemeStore } from "@/stores/theme";

const themeStore = useThemeStore();
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">外观</h2>

    <!-- 主题模式 -->
    <div class="appearance-section">
      <div class="section-head">主题模式</div>
      <a-radio-group v-model:value="themeStore.mode" button-style="solid">
        <a-radio-button value="light">浅色</a-radio-button>
        <a-radio-button value="dark">深色</a-radio-button>
        <a-radio-button value="auto">跟随系统</a-radio-button>
      </a-radio-group>
      <p class="hint">
        选择界面主题模式。"跟随系统"将根据操作系统的设置自动切换。
      </p>
    </div>

    <!-- 主题色 -->
    <div class="appearance-section">
      <div class="section-head">主题色</div>
      <div class="preset-list">
        <div
          v-for="preset in ['blue', 'emerald', 'violet', 'amber', 'rose']"
          :key="preset"
          class="preset-item"
          :class="{ active: themeStore.preset === preset }"
          @click="themeStore.setPreset(preset as any)"
        >
          <div class="preset-color" :class="`preset-${preset}`"></div>
          <span class="preset-name">{{ preset }}</span>
        </div>
      </div>
      <p class="hint">
        选择主题色。主题色将应用于按钮、链接等界面元素。
      </p>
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

.appearance-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}

.appearance-section:last-child {
  border-bottom: none;
}

.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}

.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin-top: 8px;
  line-height: 1.6;
}

/* 主题色选择 */
.preset-list {
  display: flex;
  gap: var(--spacing-md);
  flex-wrap: wrap;
}

.preset-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--spacing-xs);
  cursor: pointer;
  padding: var(--spacing-sm);
  border-radius: var(--radius-md);
  transition: all var(--transition-fast);
}

.preset-item:hover {
  background: var(--bg-elevated);
}

.preset-item.active {
  background: var(--color-primary-bg);
}

.preset-color {
  width: 40px;
  height: 40px;
  border-radius: var(--radius-md);
  border: 2px solid transparent;
}

.preset-item.active .preset-color {
  border-color: var(--color-primary);
}

.preset-blue {
  background: #5e6ad2;
}

.preset-emerald {
  background: #10b981;
}

.preset-violet {
  background: #8b5cf6;
}

.preset-amber {
  background: #f59e0b;
}

.preset-rose {
  background: #f43f5e;
}

.preset-name {
  font-size: 12px;
  color: var(--text-secondary);
  text-transform: capitalize;
}
</style>
