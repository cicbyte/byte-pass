<script setup lang="ts">
import { computed, h, onMounted } from "vue";
import { storeToRefs } from "pinia";
import { ConfigProvider, notification } from "ant-design-vue";
import zhCN from "ant-design-vue/es/locale/zh_CN";
import { useThemeStore } from "@/stores/theme";
import { useVaultStore } from "@/stores/vault";
import AppLayout from "@/components/layout/AppLayout.vue";
import Unlock from "@/views/unlock/index.vue";
import { api } from "@/api";

const themeStore = useThemeStore();
const vaultStore = useVaultStore();
const { antdTheme } = storeToRefs(themeStore);
const isUnlocked = computed(() => vaultStore.isUnlocked);

// 启动时检查全局快捷键注册情况，冲突时告知用户（打包版没有 stderr 可看）
onMounted(async () => {
  try {
    const warnings = await api.shortcutWarnings();
    if (warnings.length > 0) {
      notification.warning({
        message: "部分全局快捷键注册失败",
        description: () =>
          h(
            "div",
            null,
            warnings.map((w) => h("div", { key: w }, w))
          ),
        duration: 0,
      });
    }
  } catch (e) {
    console.error("获取快捷键警告失败:", e);
  }
});
</script>

<template>
  <ConfigProvider :theme="(antdTheme as any)" :locale="zhCN">
    <!-- 未解锁：保险库选择/创建/解锁页（自动锁定时也会回到此页面） -->
    <Unlock v-if="!isUnlocked" />

    <!-- 主应用布局 -->
    <AppLayout v-else />
  </ConfigProvider>
</template>
