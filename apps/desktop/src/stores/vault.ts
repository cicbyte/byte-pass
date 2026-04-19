/**
 * Vault 状态 store
 *
 * 管理 vault 的解锁状态和当前保险库信息
 */
import { defineStore } from "pinia";
import { ref } from "vue";

export const useVaultStore = defineStore("vault", () => {
  const isUnlocked = ref(false);
  const vaultName = ref("");

  function unlock(name: string) {
    vaultName.value = name;
    isUnlocked.value = true;
  }

  function lock() {
    vaultName.value = "";
    isUnlocked.value = false;
  }

  return {
    isUnlocked,
    vaultName,
    unlock,
    lock,
  };
});
