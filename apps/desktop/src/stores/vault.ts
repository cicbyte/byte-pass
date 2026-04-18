/**
 * Vault 状态 store
 *
 * 管理 vault 的解锁状态，控制解锁页面的显示
 */
import { defineStore } from "pinia";
import { ref } from "vue";

export const useVaultStore = defineStore("vault", () => {
  const isUnlocked = ref(false);

  function unlock() {
    isUnlocked.value = true;
  }

  function lock() {
    isUnlocked.value = false;
  }

  return {
    isUnlocked,
    unlock,
    lock,
  };
});
