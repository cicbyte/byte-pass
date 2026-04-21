<script setup lang="ts">
import { computed } from "vue";
import { storeToRefs } from "pinia";
import { ConfigProvider } from "ant-design-vue";
import zhCN from "ant-design-vue/es/locale/zh_CN";
import { useThemeStore } from "@/stores/theme";
import { useVaultStore } from "@/stores/vault";
import AppLayout from "@/components/layout/AppLayout.vue";
import Unlock from "@/views/unlock/index.vue";
import Locked from "@/views/locked/index.vue";

const themeStore = useThemeStore();
const vaultStore = useVaultStore();
const { antdTheme } = storeToRefs(themeStore);
const isUnlocked = computed(() => vaultStore.isUnlocked);
const isAutoLocked = computed(() => vaultStore.isAutoLocked);
</script>

<template>
  <ConfigProvider :theme="(antdTheme as any)" :locale="zhCN">
    <!-- 自动锁定：快速解锁覆盖层 -->
    <Locked v-if="isAutoLocked" />

    <!-- 未解锁：完整保险库选择/创建页 -->
    <Unlock v-else-if="!isUnlocked" />

    <!-- 主应用布局 -->
    <AppLayout v-else />
  </ConfigProvider>
</template>
