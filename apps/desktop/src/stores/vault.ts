/**
 * Vault 状态 store
 *
 * 管理 vault 的解锁状态和当前保险库信息
 * 支持自动锁定：监听用户活动，超时后自动锁定
 * 支持快捷键锁定：监听后端 vault:locked 事件
 */
import { defineStore } from "pinia";
import { ref, onUnmounted } from "vue";
import { listen } from "@tauri-apps/api/event";
import { lockVault, getConfig } from "@/api/vault";

export const useVaultStore = defineStore("vault", () => {
  const isUnlocked = ref(false);
  const vaultName = ref("");

  // 自动锁定相关
  let lastActivity = Date.now();
  let idleCheckTimer: ReturnType<typeof setInterval> | null = null;
  const IDLE_CHECK_INTERVAL = 30_000;

  // 监听后端锁定事件（快捷键/系统锁屏触发）。
  // 仅在 UI 仍为解锁态时执行 lock()：自动锁定路径前端已先 autoLock()（保留
  // vaultName 以便"已自动锁定"预选），此处跳过避免把预选状态清掉
  const unlistenPromise = listen("vault:locked", () => {
    if (isUnlocked.value) lock();
  });

  // 组件卸载时清理监听器
  onUnmounted(() => {
    unlistenPromise.then((unlisten) => unlisten());
  });

  function unlock(name: string) {
    vaultName.value = name;
    isUnlocked.value = true;
    lastActivity = Date.now();
    startIdleMonitor();
  }

  /** 自动锁定：保留 vaultName，回到解锁页 */
  function autoLock() {
    isUnlocked.value = false;
    stopIdleMonitor();
  }

  /** 手动锁定：清除所有状态，回到解锁页 */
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
            autoLock();
          }
        }
      } catch (e) {
    console.error("操作失败:", e);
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
    autoLock,
    lock,
  };
});
