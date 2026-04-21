<script setup lang="ts">
/**
 * 自动锁定覆盖层 — 快速重新输入密码解锁
 *
 * 与 Unlock.vue（完整保险库选择/创建流程）不同，
 * 此组件只显示当前保险库名 + 密码输入 + 解锁按钮。
 */
import { ref } from "vue";
import { LockOutlined } from "@ant-design/icons-vue";
import { useVaultStore } from "@/stores/vault";
import { unlockVault } from "@/api/vault";
import { message } from "ant-design-vue";

const vaultStore = useVaultStore();
const password = ref("");
const loading = ref(false);
const shakeError = ref(false);

async function handleUnlock() {
  if (!password.value) return;
  loading.value = true;
  try {
    const res = await unlockVault(vaultStore.vaultName, password.value);
    if (res.success) {
      vaultStore.unlock(vaultStore.vaultName);
      password.value = "";
    } else {
      message.error(res.error || "密码错误");
      shakeError.value = true;
      setTimeout(() => { shakeError.value = false; }, 500);
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="locked-overlay">
    <div class="locked-card" :class="{ shake: shakeError }">
      <div class="locked-icon">
        <LockOutlined />
      </div>
      <div class="locked-vault">{{ vaultStore.vaultName }}</div>
      <div class="locked-hint">已自动锁定，请输入密码继续</div>
      <a-input-password
        v-model:value="password"
        placeholder="主密码"
        size="large"
        autofocus
        @pressEnter="handleUnlock"
      />
      <a-button
        type="primary"
        block
        size="large"
        :loading="loading"
        :disabled="!password"
        @click="handleUnlock"
      >
        解锁
      </a-button>
    </div>
  </div>
</template>

<style scoped>
.locked-overlay {
  position: fixed;
  inset: 0;
  z-index: 9999;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--bg-base);
}

.locked-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  width: 100%;
  max-width: 320px;
  padding: 40px 32px;
}

.locked-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 64px;
  height: 64px;
  border-radius: 16px;
  background: var(--color-primary-bg);
  font-size: 28px;
  color: var(--color-primary);
  margin-bottom: 8px;
}

.locked-vault {
  font-size: 18px;
  font-weight: 700;
  color: var(--text-primary);
  font-family: "JetBrains Mono", monospace;
}

.locked-hint {
  font-size: 13px;
  color: var(--text-tertiary);
  margin-bottom: 8px;
}

.shake {
  animation: shake 0.4s ease;
}

@keyframes shake {
  0%, 100% { transform: translateX(0); }
  20% { transform: translateX(-8px); }
  40% { transform: translateX(8px); }
  60% { transform: translateX(-4px); }
  80% { transform: translateX(4px); }
}
</style>
