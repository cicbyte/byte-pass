<script setup lang="ts">
/**
 * 外观分区（设置 → 外观）— byte-pass 密码管理器
 *
 * 三个子 tab：配色方案 / 壁纸 / 动画
 */
import { ref } from "vue";
import { useThemeStore } from "@/stores/theme";
import AppearanceForm from "./AppearanceForm.vue";
import WallpaperSection from "./WallpaperSection.vue";
import AnimationForm from "./AnimationForm.vue";

const themeStore = useThemeStore();
const activeTab = ref<"theme" | "wallpaper" | "animation">("theme");

const tabs = [
  { key: "theme", label: "配色方案" },
  { key: "wallpaper", label: "壁纸" },
  { key: "animation", label: "动画" },
] as const;
</script>

<template>
  <section class="pane pane-appearance">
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

    <!-- 二级 tab 导航 -->
    <div class="sub-tabs">
      <button
        v-for="tab in tabs"
        :key="tab.key"
        class="sub-tab"
        :class="{ active: activeTab === tab.key }"
        @click="activeTab = tab.key"
      >
        {{ tab.label }}
      </button>
    </div>

    <!-- 配色方案 -->
    <AppearanceForm v-if="activeTab === 'theme'" />

    <!-- 壁纸 -->
    <WallpaperSection v-else-if="activeTab === 'wallpaper'" />

    <!-- 动画 -->
    <AnimationForm v-else-if="activeTab === 'animation'" />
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

/* 二级 tab 导航 */
.sub-tabs {
  display: flex;
  gap: 4px;
  margin-bottom: var(--spacing-md);
  border-bottom: 1px solid var(--border-light);
}

.sub-tab {
  padding: 8px 16px;
  border: none;
  border-bottom: 2px solid transparent;
  background: transparent;
  color: var(--text-tertiary);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all var(--transition-fast);
  margin-bottom: -1px;
}

.sub-tab:hover {
  color: var(--text-primary);
}

.sub-tab.active {
  color: var(--color-primary);
  border-bottom-color: var(--color-primary);
  font-weight: 600;
}
</style>
