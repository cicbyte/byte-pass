<script setup lang="ts">
import { computed } from "vue";
import { storeToRefs } from "pinia";
import { ConfigProvider } from "ant-design-vue";
import zhCN from "ant-design-vue/es/locale/zh_CN";
import { useThemeStore } from "@/stores/theme";
import { useVaultStore } from "@/stores/vault";
import AppLayout from "@/components/layout/AppLayout.vue";
import Unlock from "@/views/unlock/index.vue";

const themeStore = useThemeStore();
const vaultStore = useVaultStore();
const { antdTheme } = storeToRefs(themeStore);
const isUnlocked = computed(() => vaultStore.isUnlocked);
</script>

<template>
  <ConfigProvider :theme="(antdTheme as any)" :locale="zhCN">
    <!-- 未解锁：保险库选择/创建/解锁页（自动锁定时也会回到此页面） -->
    <Unlock v-if="!isUnlocked" />

    <!-- 主应用布局 -->
    <AppLayout v-else />
  </ConfigProvider>
</template>
