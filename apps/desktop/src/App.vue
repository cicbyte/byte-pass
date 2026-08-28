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
import { invoke } from "@tauri-apps/api/core";

const themeStore = useThemeStore();
const vaultStore = useVaultStore();
const { antdTheme } = storeToRefs(themeStore);
const isUnlocked = computed(() => vaultStore.isUnlocked);

// 启动时检查全局快捷键注册情况，冲突时告知用户（打包版没有 stderr 可看）
onMounted(async () => {
  // 锁定状态以后端为准：应用被强杀后 WebView2 可能恢复出残留的"已解锁"UI，
  // 而后端（新进程）实际处于锁定态——此处一次性纠偏，避免显示可交互的假解锁界面
  try {
    const locked: boolean = await invoke("is_vault_locked");
    if (locked && vaultStore.isUnlocked) {
      console.warn("[byte-pass] 检测到 UI 与后端锁定状态不一致（可能是异常恢复），已重置为锁定");
      vaultStore.lock();
    }
  } catch (e) {
    console.error("同步锁定状态失败:", e);
  }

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
