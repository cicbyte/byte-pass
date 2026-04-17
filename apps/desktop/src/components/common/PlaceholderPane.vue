<script setup lang="ts">
/**
 * 通用占位面板
 *
 * F0b 阶段为博客各域路由（仪表盘/文章/分类/标签/媒体）提供最小可渲染视图，
 * 后续功能（F2+）逐步替换为真实实现。status 写入底栏状态项。
 */
import { onMounted } from "vue";
import { useLayoutStore } from "@/stores/layout";

const props = defineProps<{ title: string; desc?: string; status?: string }>();

const layout = useLayoutStore();

onMounted(() => {
  layout.setStatusItems([{ key: "view", text: props.status ?? props.title }]);
});
</script>

<template>
  <div class="placeholder-pane">
    <h1 class="ph-title">{{ title }}</h1>
    <p class="ph-desc">{{ desc ?? "该模块正在建设中" }}</p>
  </div>
</template>

<style scoped>
.placeholder-pane {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  gap: 12px;
  color: var(--text-tertiary);
}
.ph-title {
  font-size: 22px;
  font-weight: 600;
  color: var(--text-secondary);
  margin: 0;
}
.ph-desc {
  font-size: 13px;
  margin: 0;
}
</style>
