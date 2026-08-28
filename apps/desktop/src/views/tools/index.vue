<script setup lang="ts">
/**
 * 工具箱（密码组下的单页面）
 *
 * 每个工具一张卡片，点击以弹框打开，用完即关不占路由。
 * 新增工具：在 tools 数组加一项 + 提供对应弹框组件即可。
 */
import { ref, computed, onMounted, type Component } from "vue";
import {
  KeyOutlined,
  SafetyOutlined,
  ToolOutlined,
  RightOutlined,
} from "@ant-design/icons-vue";
import { useLayoutStore } from "@/stores/layout";
import GeneratorTool from "./components/GeneratorTool.vue";
import TotpTool from "./components/TotpTool.vue";

const layout = useLayoutStore();

interface ToolDef {
  key: "generator" | "totp";
  title: string;
  description: string;
  icon: Component;
  /** 弹框宽度 */
  width: number;
}

const tools: ToolDef[] = [
  {
    key: "generator",
    title: "密码生成器",
    description: "随机密码与口令短语，可配置长度与字符集",
    icon: KeyOutlined,
    width: 600,
  },
  {
    key: "totp",
    title: "TOTP 验证码",
    description: "所有两步验证条目的实时验证码，点击复制",
    icon: SafetyOutlined,
    width: 560,
  },
];

const activeTool = ref<ToolDef | null>(null);
const modalWidth = computed(() => activeTool.value?.width ?? 600);

onMounted(() => {
  layout.setStatusItems([{ key: "view", text: "工具箱" }]);
});
</script>

<template>
  <div class="tools-page">
    <div class="page-header">
      <h2 class="page-title">
        <ToolOutlined class="title-icon" />
        工具箱
      </h2>
      <p class="page-desc">常用小工具集合，点击卡片打开</p>
    </div>

    <div class="tools-grid">
      <button
        v-for="tool in tools"
        :key="tool.key"
        class="tool-card"
        @click="activeTool = tool"
      >
        <div class="tool-card-icon">
          <component :is="tool.icon" />
        </div>
        <div class="tool-card-body">
          <span class="tool-card-title">{{ tool.title }}</span>
          <span class="tool-card-desc">{{ tool.description }}</span>
        </div>
        <RightOutlined class="tool-card-arrow" />
      </button>
    </div>

    <!-- 工具弹框：关闭即销毁，重新打开时各工具重新初始化 -->
    <a-modal
      :open="!!activeTool"
      :width="modalWidth"
      :footer="null"
      destroy-on-close
      @cancel="activeTool = null"
    >
      <template #title>
        <span class="modal-title">
          <component v-if="activeTool" :is="activeTool.icon" class="modal-title-icon" />
          {{ activeTool?.title }}
        </span>
      </template>
      <GeneratorTool v-if="activeTool?.key === 'generator'" />
      <TotpTool v-else-if="activeTool?.key === 'totp'" />
    </a-modal>
  </div>
</template>

<style scoped>
.tools-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
  /* 与设置页一致的半透明面板底：标题/卡片/空状态统一承托，壁纸隐现 */
  background: var(--bg-surface);
}

.page-header {
  margin-bottom: var(--spacing-xl);
}
.page-title {
  font-size: 20px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0;
  display: flex;
  align-items: center;
  gap: 8px;
}
.title-icon {
  color: var(--color-primary);
}
.page-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  margin: 4px 0 0 0;
}

.tools-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 14px;
  max-width: 760px;
}

.tool-card {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 18px 16px;
  text-align: left;
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: 10px;
  cursor: pointer;
  transition: all var(--transition-fast);
  font-family: inherit;
}

.tool-card:hover {
  border-color: var(--color-primary-border);
  transform: translateY(-1px);
}

.tool-card:active {
  transform: translateY(0);
}

.tool-card-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 42px;
  height: 42px;
  border-radius: 10px;
  background: var(--color-primary-bg);
  color: var(--color-primary);
  font-size: 19px;
  flex-shrink: 0;
}

.tool-card-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.tool-card-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.tool-card-desc {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}

.tool-card-arrow {
  font-size: 12px;
  color: var(--text-disabled);
  flex-shrink: 0;
  transition: all var(--transition-fast);
}

.tool-card:hover .tool-card-arrow {
  color: var(--color-primary);
  transform: translateX(2px);
}

.modal-title {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 15px;
  font-weight: 600;
}
.modal-title-icon {
  color: var(--color-primary);
  font-size: 16px;
}
</style>
