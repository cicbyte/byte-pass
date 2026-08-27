<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import VaultModals from "./VaultModals.vue";
import PasswordStrengthBar from "./PasswordStrengthBar.vue";
import { useRouter, useRoute } from "vue-router";
import {
  LockOutlined,
  KeyOutlined,
  MinusOutlined,
  BorderOutlined,
  CloseOutlined,
  PlusOutlined,
  DeleteOutlined,
  DownOutlined,
  ImportOutlined,
} from "@ant-design/icons-vue";
import {
  createVault,
  unlockVault,
  listVaults,
  deleteVault,
  importVault,
  hasVaults as checkHasVaults,
  getHint,
  biometricStatus,
  biometricUnlock,
} from "@/api/vault";
import { open } from "@tauri-apps/plugin-dialog";
import type { VaultEntry } from "@/api/vault";
import { useVaultStore } from "@/stores/vault";
import { useThemeStore } from "@/stores/theme";
import { message, Modal } from "ant-design-vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { h } from "vue";
import { ExclamationCircleOutlined } from "@ant-design/icons-vue";

const vaultStore = useVaultStore();
const themeStore = useThemeStore();
const router = useRouter();
const route = useRoute();
const appWindow = getCurrentWindow();

const password = ref("");
const confirmPassword = ref("");
const hint = ref("");
const loading = ref(false);
const hasVaults = ref(false);
const vaultList = ref<VaultEntry[]>([]);
const selectedVault = ref("");
const viewMode = ref<"select" | "unlock" | "create">("select");

// 自动锁定状态：vaultName 有值说明是自动锁定
const isAutoLocked = computed(() => !!vaultStore.vaultName);

// Windows Hello 快速解锁
const bioEnabled = ref(false);
const bioLoading = ref(false);
const createModalVisible = ref(false);
const newVaultName = ref("");
const newVaultPassword = ref("");
const newVaultConfirm = ref("");
const newVaultHint = ref("");
const createLoading = ref(false);
const importModalVisible = ref(false);
const importFilePath = ref("");
const importVaultName = ref("");
const importLoading = ref(false);

onMounted(async () => {
  try {
    hasVaults.value = await checkHasVaults();
    const queryVault = route.query.vault as string;
    const queryAction = route.query.action as string;

    // 自动锁定：直接进入解锁模式，选择上次的保险库
    if (vaultStore.vaultName && hasVaults.value) {
      vaultList.value = await listVaults();
      selectedVault.value = vaultStore.vaultName;
      hint.value = vaultList.value.find((v) => v.name === vaultStore.vaultName)?.hint ?? "";
      viewMode.value = "unlock";
    } else if (queryAction === "create") {
      if (hasVaults.value) vaultList.value = await listVaults();
      viewMode.value = hasVaults.value ? "select" : "create";
      if (hasVaults.value) openCreateModal();
    } else if (hasVaults.value) {
      vaultList.value = await listVaults();
      if (queryVault && vaultList.value.some((v) => v.name === queryVault)) {
        selectedVault.value = queryVault;
        hint.value = vaultList.value.find((v) => v.name === queryVault)?.hint ?? "";
        viewMode.value = "unlock";
      } else if (vaultList.value.length === 1) {
        selectedVault.value = vaultList.value[0].name;
        viewMode.value = "unlock";
        hint.value = vaultList.value[0].hint;
      } else {
        viewMode.value = "select";
      }
    } else {
      viewMode.value = "create";
    }
  } catch (e) {
    console.error("操作失败:", e); /* ignore */ }
});

async function selectVault(entry: VaultEntry) {
  selectedVault.value = entry.name;
  hint.value = entry.hint;
  password.value = "";
  viewMode.value = "unlock";
}

function backToList() {
  viewMode.value = "select";
  selectedVault.value = "";
  password.value = "";
  hint.value = "";
}

watch(selectedVault, async (name) => {
  bioEnabled.value = false;
  if (name) {
    try { hint.value = await getHint(name); } catch (e) {
    console.error("操作失败:", e); hint.value = ""; }
    try {
      const status = await biometricStatus(name);
      bioEnabled.value = status.enabled && status.available;
    } catch (e) {
      console.error("获取快速解锁状态失败:", e);
    }
  }
});

async function handleBioUnlock() {
  if (!selectedVault.value || bioLoading.value) return;
  bioLoading.value = true;
  try {
    const result = await biometricUnlock(selectedVault.value);
    if (result.success) {
      vaultStore.unlock(selectedVault.value);
      router.push("/list");
      message.success("解锁成功");
    } else {
      message.error(result.error || "Windows Hello 解锁失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    bioLoading.value = false;
  }
}

const isCreateFormValid = computed(() =>
  newVaultName.value.trim().length > 0 &&
  newVaultPassword.value.length >= 8 &&
  newVaultPassword.value === newVaultConfirm.value
);

async function handleCreate() {
  if (newVaultPassword.value !== newVaultConfirm.value) { message.error("两次输入的密码不一致"); return; }
  if (newVaultPassword.value.length < 8) { message.error("密码长度至少 8 位"); return; }
  if (!newVaultName.value.trim()) { message.error("请输入保险库名称"); return; }
  createLoading.value = true;
  try {
    const result = await createVault(newVaultName.value.trim(), newVaultPassword.value, newVaultHint.value);
    if (result.success) {
      message.success("保险库创建成功");
      createModalVisible.value = false;
      vaultList.value = await listVaults();
      hasVaults.value = true;
      const name = newVaultName.value.trim();
      const unlockResult = await unlockVault(name, newVaultPassword.value);
      if (unlockResult.success) {
        vaultStore.unlock(name);
        router.push("/list");
      } else {
        message.error(unlockResult.error || "自动解锁失败，请手动解锁");
        viewMode.value = "unlock";
        selectedVault.value = name;
      }
    } else {
      message.error(result.error || "创建失败");
    }
  } catch (e: any) { message.error(e.toString()); }
  finally { createLoading.value = false; }
}

async function handleUnlock() {
  if (!password.value) { message.error("请输入主密码"); return; }
  if (!selectedVault.value) { message.error("请先选择保险库"); return; }
  loading.value = true;
  try {
    const result = await unlockVault(selectedVault.value, password.value);
    if (result.success) {
      vaultStore.unlock(selectedVault.value);
      router.push("/list");
      message.success("解锁成功");
    } else { message.error(result.error || "解锁失败"); }
  } catch (e: any) { message.error(e.toString()); }
  finally { loading.value = false; }
}

function handleDeleteVault(entry: VaultEntry, e: Event) {
  e.stopPropagation();
  Modal.confirm({
    title: "删除保险库",
    icon: h(ExclamationCircleOutlined),
    content: `确定要删除保险库「${entry.name}」吗？此操作不可恢复！`,
    okText: "删除", okType: "danger", cancelText: "取消",
    async onOk() {
      const res = await deleteVault(entry.name);
      if (res.success) {
        message.success("保险库已删除");
        vaultList.value = vaultList.value.filter((v) => v.name !== entry.name);
        if (vaultList.value.length === 0) { hasVaults.value = false; viewMode.value = "create"; }
      } else { message.error(res.error || "删除失败"); }
    },
  });
}

function openCreateModal() {
  newVaultName.value = ""; newVaultPassword.value = ""; newVaultConfirm.value = ""; newVaultHint.value = "";
  createModalVisible.value = true;
}

async function openImportDialog() {
  try {
    const selected = await open({
      filters: [{ name: "保险库文件", extensions: ["bps"] }],
      multiple: false,
    });
    if (!selected) return;
    importFilePath.value = selected as string;
    const fileName = (selected as string).split(/[\\/]/).pop() ?? "";
    importVaultName.value = fileName.replace(/\.bps$/i, "");
    importModalVisible.value = true;
  } catch (e) {
    console.error("操作失败:", e); /* ignore */ }
}

async function handleImport() {
  if (!importVaultName.value.trim()) { message.error("请输入保险库名称"); return; }
  importLoading.value = true;
  try {
    const res = await importVault(importFilePath.value, importVaultName.value.trim());
    if (res.success) {
      message.success("保险库导入成功");
      importModalVisible.value = false;
      vaultList.value = await listVaults();
      hasVaults.value = true;
      viewMode.value = "select";
    } else { message.error(res.error || "导入失败"); }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    importLoading.value = false;
  }
}
</script>

<template>
  <div class="unlock-root">
    <!-- 自定义标题栏 -->
    <div class="titlebar" data-tauri-drag-region>
      <div class="titlebar-left" data-tauri-drag-region>
        <LockOutlined class="titlebar-icon" />
        <span class="titlebar-text">byte-pass</span>
      </div>
      <div class="titlebar-right">
        <button class="win-btn" title="切换主题" @click="themeStore.setMode(themeStore.isDark ? 'light' : 'dark')">
          <svg v-if="themeStore.isDark" class="theme-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="5" />
            <line x1="12" y1="1" x2="12" y2="3" />
            <line x1="12" y1="21" x2="12" y2="23" />
            <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
            <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
            <line x1="1" y1="12" x2="3" y2="12" />
            <line x1="21" y1="12" x2="23" y2="12" />
            <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
            <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
          </svg>
          <svg v-else class="theme-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
          </svg>
        </button>
        <span class="win-divider" />
        <button class="win-btn" title="最小化" @click="appWindow.minimize()">
          <MinusOutlined />
        </button>
        <button class="win-btn" title="最大化" @click="appWindow.toggleMaximize()">
          <BorderOutlined />
        </button>
        <button class="win-btn win-close" title="关闭" @click="appWindow.close()">
          <CloseOutlined />
        </button>
      </div>
    </div>

    <!-- 主内容区 -->
    <div class="unlock-content">
      <!-- 左侧品牌区 -->
      <div class="brand-side">
        <div class="brand-inner">
          <div class="brand-icon">
            <LockOutlined />
          </div>
          <h1 class="brand-title">byte-pass</h1>
          <p class="brand-desc">安全 · 本地 · 隐私</p>
          <div class="brand-features">
            <div class="feature-item">
              <span class="feature-dot" />
              <span>端到端加密</span>
            </div>
            <div class="feature-item">
              <span class="feature-dot" />
              <span>数据不离开设备</span>
            </div>
            <div class="feature-item">
              <span class="feature-dot" />
              <span>开源可审计</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 右侧表单区 -->
      <div class="form-side">
        <div class="form-card">

          <!-- 模式1：选择保险库 -->
          <template v-if="viewMode === 'select'">
            <div class="form-header">
              <h2 class="form-title">选择保险库</h2>
              <p class="form-subtitle">选择一个保险库进行解锁</p>
            </div>
            <div class="vault-list">
              <div
                v-for="entry in vaultList"
                :key="entry.name"
                class="vault-item"
                @click="selectVault(entry)"
              >
                <div class="vault-item-icon">
                  <LockOutlined />
                </div>
                <div class="vault-item-info">
                  <span class="vault-item-name">{{ entry.name }}</span>
                  <span class="vault-item-hint" v-if="entry.hint">{{ entry.hint }}</span>
                </div>
                <button
                  class="vault-item-delete"
                  title="删除"
                  @click="handleDeleteVault(entry, $event)"
                >
                  <DeleteOutlined />
                </button>
              </div>
            </div>
            <div class="vault-actions">
              <a-button block size="large" class="create-btn" @click="openCreateModal">
                <template #icon><PlusOutlined /></template>
                新建保险库
              </a-button>
              <a-button block size="large" @click="openImportDialog">
                <template #icon><ImportOutlined /></template>
                导入保险库
              </a-button>
            </div>
          </template>

          <!-- 模式2：解锁保险库 -->
          <template v-else-if="viewMode === 'unlock'">
            <div class="form-header">
              <div class="unlock-icon-wrap">
                <LockOutlined class="unlock-icon" />
              </div>
              <h2 class="form-title">{{ selectedVault }}</h2>
              <p class="form-subtitle">{{ isAutoLocked ? '已自动锁定，请输入密码继续' : '输入主密码解锁' }}</p>
            </div>

            <a-form layout="vertical" class="form-body">
              <!-- Windows Hello 快速解锁 -->
              <a-button
                v-if="bioEnabled"
                type="primary"
                block
                size="large"
                class="bio-btn"
                :loading="bioLoading"
                @click="handleBioUnlock"
              >
                <template #icon>
                  <svg class="bio-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 10a2 2 0 0 0-2 2c0 1.02-.1 2.51-.26 4" />
                    <path d="M14 13.12c0 2.38 0 6.38-1 8.88" />
                    <path d="M17.29 21.02c.12-.6.43-2.3.5-3.02" />
                    <path d="M2 12a10 10 0 0 1 18-6" />
                    <path d="M2 16h.01" />
                    <path d="M21.8 16c.2-2 .131-5.354 0-6" />
                    <path d="M5 19.5C5.5 18 6 15 6 12a6 6 0 0 1 .34-2" />
                    <path d="M8.65 22c.21-.66.45-1.32.57-2" />
                    <path d="M9 6.8a6 6 0 0 1 9 5.2v2" />
                  </svg>
                </template>
                使用 Windows Hello 解锁
              </a-button>
              <div v-if="bioEnabled" class="bio-divider">或输入主密码</div>

              <a-form-item label="主密码" name="password" class="form-item">
                <a-input-password
                  v-model:value="password"
                  placeholder="请输入主密码"
                  size="large"
                  autofocus
                  @pressEnter="handleUnlock"
                />
              </a-form-item>

              <div v-if="hint" class="hint-section">
                <KeyOutlined class="hint-icon" />
                <span class="hint-text">{{ hint }}</span>
              </div>

              <a-button
                type="primary"
                block
                size="large"
                :loading="loading"
                class="submit-btn"
                @click="handleUnlock"
              >
                解锁
              </a-button>

              <a-button
                v-if="vaultList.length > 1"
                block
                size="large"
                class="back-btn"
                @click="backToList"
              >
                返回选择
              </a-button>
            </a-form>
          </template>

          <!-- 模式3：首次使用，创建保险库 -->
          <template v-else-if="viewMode === 'create'">
            <div class="form-header">
              <h2 class="form-title">创建保险库</h2>
              <p class="form-subtitle">设置主密码以保护你的密码库</p>
            </div>

            <a-form layout="vertical" class="form-body" @submit.prevent>
              <a-form-item label="保险库名称" name="name" class="form-item">
                <a-input
                  v-model:value="newVaultName"
                  placeholder="例如：个人、工作"
                  size="large"
                  autofocus
                />
              </a-form-item>

              <a-form-item label="主密码" name="password" class="form-item">
                <a-input-password
                  v-model:value="newVaultPassword"
                  placeholder="请输入主密码（至少 8 位）"
                  size="large"
                />
                <PasswordStrengthBar :password="newVaultPassword" />
              </a-form-item>

              <a-form-item label="确认密码" name="confirmPassword" class="form-item">
                <a-input-password
                  v-model:value="newVaultConfirm"
                  placeholder="请再次输入主密码"
                  size="large"
                />
              </a-form-item>

              <a-form-item label="密码提示（可选）" name="hint" class="form-item">
                <a-input
                  v-model:value="newVaultHint"
                  placeholder="帮助你记住密码的提示"
                  size="large"
                />
              </a-form-item>

              <a-button
                type="primary"
                block
                size="large"
                :disabled="!isCreateFormValid"
                :loading="createLoading"
                class="submit-btn"
                @click="handleCreate"
              >
                创建保险库
              </a-button>
            </a-form>
          </template>

        </div>
      </div>
    </div>

    <VaultModals
      v-model:createOpen="createModalVisible"
      v-model:createName="newVaultName"
      v-model:createPassword="newVaultPassword"
      v-model:createConfirm="newVaultConfirm"
      v-model:createHint="newVaultHint"
      :createLoading="createLoading"
      @create="handleCreate"
      v-model:importOpen="importModalVisible"
      v-model:importName="importVaultName"
      :importLoading="importLoading"
      :importPath="importFilePath"
      @import="handleImport"
    />
  </div>
</template>

<style scoped src="./unlock.css"></style>
