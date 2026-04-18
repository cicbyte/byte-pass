<script setup lang="ts">
import { ref, onMounted } from "vue";
import {
  LockOutlined,
  CopyOutlined,
  BgColorsOutlined,
  InfoCircleOutlined,
  ExportOutlined,
  ImportOutlined,
} from "@ant-design/icons-vue";
import { getConfig, updateConfig } from "@/api/vault";
import type { Config } from "@/api/vault";
import { useThemeStore } from "@/stores/theme";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";

const themeStore = useThemeStore();
const layout = useLayoutStore();

const tabs = [
  { key: "security", icon: LockOutlined, label: "安全" },
  { key: "appearance", icon: BgColorsOutlined, label: "外观" },
  { key: "data", icon: ExportOutlined, label: "数据" },
  { key: "about", icon: InfoCircleOutlined, label: "关于" },
];

const activeTab = ref("security");
const loading = ref(false);

const config = ref<Config>({
  auto_lock_minutes: 5,
  clipboard_clear_seconds: 20,
  theme: "dark",
  language: "zh",
});

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "设置" }]);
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

function handleExport() {
  message.info("导出功能开发中...");
}

function handleImport() {
  message.info("导入功能开发中...");
}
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
      <!-- 安全设置 -->
      <section v-if="activeTab === 'security'" class="pane">
        <h2 class="pane-title">安全设置</h2>
        <a-form layout="vertical">
          <a-form-item label="自动锁定时间">
            <a-select v-model:value="config.auto_lock_minutes" size="large">
              <a-select-option :value="1">1 分钟</a-select-option>
              <a-select-option :value="5">5 分钟</a-select-option>
              <a-select-option :value="10">10 分钟</a-select-option>
              <a-select-option :value="15">15 分钟</a-select-option>
              <a-select-option :value="30">30 分钟</a-select-option>
              <a-select-option :value="60">1 小时</a-select-option>
            </a-select>
            <p class="form-help">闲置多长时间后自动锁定 vault</p>
          </a-form-item>

          <a-form-item label="剪贴板清空时间">
            <a-select v-model:value="config.clipboard_clear_seconds" size="large">
              <a-select-option :value="10">10 秒</a-select-option>
              <a-select-option :value="20">20 秒</a-select-option>
              <a-select-option :value="30">30 秒</a-select-option>
              <a-select-option :value="60">1 分钟</a-select-option>
              <a-select-option :value="120">2 分钟</a-select-option>
            </a-select>
            <p class="form-help">复制密码后多长时间自动清空剪贴板</p>
          </a-form-item>

          <a-form-item>
            <a-button type="primary" size="large" :loading="loading" @click="handleSave">
              保存设置
            </a-button>
          </a-form-item>
        </a-form>
      </section>

      <!-- 外观设置 -->
      <section v-else-if="activeTab === 'appearance'" class="pane">
        <h2 class="pane-title">外观设置</h2>
        <a-form layout="vertical">
          <a-form-item label="主题模式">
            <a-radio-group v-model:value="themeStore.mode" button-style="solid">
              <a-radio-button value="light">浅色</a-radio-button>
              <a-radio-button value="dark">深色</a-radio-button>
              <a-radio-button value="auto">跟随系统</a-radio-button>
            </a-radio-group>
          </a-form-item>

          <a-form-item label="主题色">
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
          </a-form-item>
        </a-form>
      </section>

      <!-- 数据管理 -->
      <section v-else-if="activeTab === 'data'" class="pane">
        <h2 class="pane-title">数据管理</h2>
        <a-space direction="vertical" :size="16" style="width: 100%">
          <a-card>
            <a-card-meta title="导出数据" description="导出所有密码条目（JSON 格式）">
              <template #avatar>
                <ExportOutlined style="font-size: 24px; color: var(--color-primary)" />
              </template>
            </a-card-meta>
            <template #actions>
              <a-button type="primary" @click="handleExport">导出</a-button>
            </template>
          </a-card>

          <a-card>
            <a-card-meta title="导入数据" description="从 JSON 文件导入密码条目">
              <template #avatar>
                <ImportOutlined style="font-size: 24px; color: var(--color-primary)" />
              </template>
            </a-card-meta>
            <template #actions>
              <a-button @click="handleImport">导入</a-button>
            </template>
          </a-card>
        </a-space>
      </section>

      <!-- 关于 -->
      <section v-else-if="activeTab === 'about'" class="pane">
        <h2 class="pane-title">关于</h2>
        <a-descriptions bordered :column="1">
          <a-descriptions-item label="应用名称">byte-pass</a-descriptions-item>
          <a-descriptions-item label="版本">0.1.0</a-descriptions-item>
          <a-descriptions-item label="描述">本地优先的密码管理器</a-descriptions-item>
          <a-descriptions-item label="技术栈">Tauri 2.0 + Rust + Vue 3</a-descriptions-item>
          <a-descriptions-item label="GitHub">
            <a href="https://github.com/cicbyte/byte-pass" target="_blank">
              cicbyte/byte-pass
            </a>
          </a-descriptions-item>
        </a-descriptions>
      </section>
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  display: flex;
  height: 100%;
  overflow: hidden;
  background: var(--bg-base);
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
  background: var(--bg-base);
}

.settings-content::-webkit-scrollbar {
  width: 8px;
}

.settings-content::-webkit-scrollbar-thumb {
  background: var(--border-base);
  border-radius: 4px;
}

.pane {
  max-width: 600px;
}

.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-lg);
}

.form-help {
  font-size: 12px;
  color: var(--text-tertiary);
  margin-top: var(--spacing-xs);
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
