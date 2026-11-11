<script setup lang="ts">
/**
 * 设置页 /settings（byte-pass 密码管理器）
 *
 * 左 180px sider：分组菜单（图标+文字，点击切换 activeTab）
 * 右 flex:1：对应分区内容，可滚动
 *
 * 各分区拆分为独立子组件（自管状态 + 自带样式）：
 * - 数据 / 偏好 / 外观 / 关于 → ./components/*
 */
import { ref, onMounted } from "vue";
import {
  DatabaseOutlined,
  BgColorsOutlined,
  ClusterOutlined,
  InfoCircleOutlined,
  SettingOutlined,
  SafetyOutlined,
  CodeOutlined,
  ThunderboltOutlined,
} from "@ant-design/icons-vue";
import StorageSection from "./components/StorageSection.vue";
import PreferencesSection from "./components/PreferencesSection.vue";
import AppearanceSection from "./components/AppearanceSection.vue";
import AboutSection from "./components/AboutSection.vue";
import VaultSection from "./components/VaultSection.vue";
import DevSection from "./components/DevSection.vue";
import ShortcutsSection from "./components/ShortcutsSection.vue";
import SyncSection from "./components/SyncSection.vue";
import { useLayoutStore } from "@/stores/layout";

const layout = useLayoutStore();

const tabs = [
  { key: "vault", icon: SafetyOutlined, label: "保险库" },
  { key: "storage", icon: DatabaseOutlined, label: "数据" },
  { key: "preferences", icon: SettingOutlined, label: "偏好" },
  { key: "shortcuts", icon: ThunderboltOutlined, label: "快捷键" },
  { key: "sync", icon: ClusterOutlined, label: "同步" },
  { key: "appearance", icon: BgColorsOutlined, label: "外观" },
  { key: "about", icon: InfoCircleOutlined, label: "关于" },
  { key: "dev", icon: CodeOutlined, label: "开发" },
];
const activeTab = ref("storage");

onMounted(() => {
  layout.setStatusItems([{ key: "view", text: "设置" }]);
});
</script>

<template>
  <div class="settings-view">
    <!-- 左：垂直分组菜单 -->
    <aside class="settings-sider">
      <div class="sider-title">设置</div>
      <ul class="group-menu">
        <li v-for="tab in tabs" :key="tab.key">
          <a
            class="menu-item"
            :class="{ active: activeTab === tab.key }"
            @click="activeTab = tab.key"
          >
            <component :is="tab.icon" />
            <span>{{ tab.label }}</span>
          </a>
        </li>
      </ul>
    </aside>

    <!-- 右：分区内容 -->
    <div class="settings-content">
      <!-- 保险库 -->
      <VaultSection v-if="activeTab === 'vault'" />

      <!-- 数据 -->
      <StorageSection v-else-if="activeTab === 'storage'" />

      <SyncSection v-else-if="activeTab === 'sync'" />

      <!-- 偏好 -->
      <PreferencesSection v-else-if="activeTab === 'preferences'" />

      <!-- 快捷键 -->
      <ShortcutsSection v-else-if="activeTab === 'shortcuts'" />

      <!-- 外观 -->
      <AppearanceSection v-else-if="activeTab === 'appearance'" />

      <!-- 关于 -->
      <AboutSection v-else-if="activeTab === 'about'" />

      <!-- 开发 -->
      <DevSection v-else-if="activeTab === 'dev'" />
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  display: flex;
  height: 100%;
  overflow: hidden;
  /* 同密码页：容器透明，底色不连片，由面板承担 */
  background: transparent;
}

/* 左侧分组菜单 */
.settings-sider {
  display: flex;
  flex-direction: column;
  min-width: 180px;
  width: 180px;
  border-right: 1px solid var(--border-light);
  padding: var(--spacing-sm);
  user-select: none;
  flex-shrink: 0;
  /* 主导航列文字密集：用与主侧栏同密度的半透明面板（--bg-surface），
     与右侧 .pane 的实面板形成两级层次 */
  background: var(--bg-surface);
}
.sider-title {
  padding: 8px 12px 14px;
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-tertiary);
}
.group-menu {
  display: flex;
  flex-direction: column;
  list-style: none;
  margin: 0;
  padding: 0;
}
.group-menu li {
  margin-bottom: 2px;
}
.menu-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  width: 100%;
  text-decoration: none;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: var(--radius-md);
  font-weight: 500;
  font-size: 13px;
  transition: all var(--transition-fast);
}
.menu-item :deep(.anticon) {
  font-size: 15px;
  opacity: 0.85;
  flex-shrink: 0;
}
.menu-item:hover {
  background: var(--bg-elevated);
  color: var(--text-primary);
}
.menu-item.active {
  background: var(--color-primary-bg);
  color: var(--color-primary);
  font-weight: 600;
}

/* 右侧内容区 */
.settings-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-y: auto;
  padding: var(--spacing-lg) var(--spacing-xl);
  /* 与左侧菜单列一致的面板底，分区靠边框分隔 */
  background: var(--bg-surface);
}
.settings-content::-webkit-scrollbar {
  width: 8px;
}
.settings-content::-webkit-scrollbar-thumb {
  background: var(--border-base);
  border-radius: 4px;
}

.pane {
  /* 占满内容区宽度；底色由 .settings-content 统一承担 */
}
/* 外观面板：撑满内容区，让自定义编辑器（可视化/JSON）flex 撑满剩余空间 */
.pane.pane-appearance {
  height: 100%;
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}

/* 二级 tab 导航（.mcp-sub-tabs 与 .sub-tabs 共享规则块，选择器保持原样不拆分） */
.sub-tabs,
.mcp-sub-tabs {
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
