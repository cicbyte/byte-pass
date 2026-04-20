/**
 * Vault 状态 store
 *
 * 管理 vault 的解锁状态和当前保险库信息
 * 支持自动锁定：监听用户活动，超时后自动锁定
 */
import { defineStore } from "pinia";
import { ref } from "vue";
import { lockVault, getConfig } from "@/api/vault";

export const useVaultStore = defineStore("vault", () => {
  const isUnlocked = ref(false);
  const vaultName = ref("");

  // 自动锁定相关
  let lastActivity = Date.now();
  let idleCheckTimer: ReturnType<typeof setInterval> | null = null;
  const IDLE_CHECK_INTERVAL = 30_000; // 每 30 秒检查一次

  function unlock(name: string) {
    vaultName.value = name;
    isUnlocked.value = true;
    lastActivity = Date.now();
    startIdleMonitor();
  }

  function lock() {
    vaultName.value = "";
    isUnlocked.value = false;
    stopIdleMonitor();
  }

  function recordActivity() {
    lastActivity = Date.now();
  }

  function startIdleMonitor() {
    stopIdleMonitor();
    // 监听用户活动
    document.addEventListener("mousemove", recordActivity);
    document.addEventListener("keydown", recordActivity);
    document.addEventListener("click", recordActivity);
    document.addEventListener("scroll", recordActivity);

    idleCheckTimer = setInterval(async () => {
      try {
        const { config } = await getConfig();
        if (config.auto_lock_minutes > 0) {
          const idleMs = Date.now() - lastActivity;
          if (idleMs > config.auto_lock_minutes * 60_000) {
            await lockVault();
            lock();
          }
        }
      } catch {
        // ignore config fetch errors
      }
    }, IDLE_CHECK_INTERVAL);
  }

  function stopIdleMonitor() {
    document.removeEventListener("mousemove", recordActivity);
    document.removeEventListener("keydown", recordActivity);
    document.removeEventListener("click", recordActivity);
    document.removeEventListener("scroll", recordActivity);
    if (idleCheckTimer) {
      clearInterval(idleCheckTimer);
      idleCheckTimer = null;
    }
  }

  return {
    isUnlocked,
    vaultName,
    unlock,
    lock,
  };
});
