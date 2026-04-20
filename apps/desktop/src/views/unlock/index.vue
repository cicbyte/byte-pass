<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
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

// 保险库列表
const vaultList = ref<VaultEntry[]>([]);
const selectedVault = ref("");

// 新建保险库弹窗
const createModalVisible = ref(false);
const newVaultName = ref("");
const newVaultPassword = ref("");
const newVaultConfirm = ref("");
const newVaultHint = ref("");
const createLoading = ref(false);

// 导入保险库弹窗
const importModalVisible = ref(false);
const importFilePath = ref("");
const importVaultName = ref("");
const importLoading = ref(false);

// 视图模式
const viewMode = ref<"select" | "unlock" | "create">("select");

onMounted(async () => {
  try {
    hasVaults.value = await checkHasVaults();
    const queryVault = route.query.vault as string;
    const queryAction = route.query.action as string;

    if (queryAction === "create") {
      // 从 Navbar "新建保险库" 跳转过来
      if (hasVaults.value) {
        vaultList.value = await listVaults();
      }
      viewMode.value = hasVaults.value ? "select" : "create";
      if (!hasVaults.value) {
        // 首次使用，直接显示创建表单
      } else {
        // 有保险库，显示列表但同时打开新建弹窗
        openCreateModal();
      }
    } else if (hasVaults.value) {
      vaultList.value = await listVaults();
      if (queryVault && vaultList.value.some((v) => v.name === queryVault)) {
        // 从 Navbar 切换保险库跳转过来，自动选中目标
        selectedVault.value = queryVault;
        hint.value = vaultList.value.find((v) => v.name === queryVault)?.hint ?? "";
        viewMode.value = "unlock";
      } else if (vaultList.value.length === 1) {
        // 只有一个保险库，直接进入解锁模式
        selectedVault.value = vaultList.value[0].name;
        viewMode.value = "unlock";
        hint.value = vaultList.value[0].hint;
      } else {
        viewMode.value = "select";
      }
    } else {
      viewMode.value = "create";
    }
  } catch {
    // ignore
  }
});

// 选择保险库后切换到解锁模式
async function selectVault(entry: VaultEntry) {
  selectedVault.value = entry.name;
  hint.value = entry.hint;
  password.value = "";
  viewMode.value = "unlock";
}

// 返回选择列表
function backToList() {
  viewMode.value = "select";
  selectedVault.value = "";
  password.value = "";
  hint.value = "";
}

// 监听 selectedVault 变化加载 hint
watch(selectedVault, async (name) => {
  if (name) {
    try {
      hint.value = await getHint(name);
    } catch {
      hint.value = "";
    }
  }
});

const passwordStrength = computed(() => {
  const pwd = newVaultPassword.value;
  if (!pwd) return null;
  const len = pwd.length;
  const hasLower = /[a-z]/.test(pwd);
  const hasUpper = /[A-Z]/.test(pwd);
  const hasDigit = /[0-9]/.test(pwd);
  const hasSymbol = /[^a-zA-Z0-9]/.test(pwd);
  let score = 0;
  if (len >= 8) score++;
  if (len >= 12) score++;
  if (len >= 16) score++;
  if (hasLower) score++;
  if (hasUpper) score++;
  if (hasDigit) score++;
  if (hasSymbol) score++;
  if (score <= 2) return { text: "弱", class: "strength-weak", percent: 25 };
  if (score <= 4) return { text: "中", class: "strength-medium", percent: 50 };
  if (score <= 6) return { text: "强", class: "strength-strong", percent: 75 };
  return { text: "非常强", class: "strength-very-strong", percent: 100 };
});

const isCreateFormValid = computed(() => {
  return (
    newVaultName.value.trim().length > 0 &&
    newVaultPassword.value.length >= 8 &&
    newVaultPassword.value === newVaultConfirm.value
  );
});

// 创建保险库
async function handleCreate() {
  if (newVaultPassword.value !== newVaultConfirm.value) {
    message.error("两次输入的密码不一致");
    return;
  }
  if (newVaultPassword.value.length < 8) {
    message.error("密码长度至少 8 位");
    return;
  }
  if (!newVaultName.value.trim()) {
    message.error("请输入保险库名称");
    return;
  }

  createLoading.value = true;
  try {
    const result = await createVault(
      newVaultName.value.trim(),
      newVaultPassword.value,
      newVaultHint.value
    );
    if (result.success) {
      message.success("保险库创建成功");
      createModalVisible.value = false;
      // 刷新列表并解锁
      vaultList.value = await listVaults();
      hasVaults.value = true;
      const name = newVaultName.value.trim();
      const password = newVaultPassword.value;
      // 调用后端解锁，加载数据到 AppState
      const unlockResult = await unlockVault(name, password);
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
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    createLoading.value = false;
  }
}

// 解锁
async function handleUnlock() {
  if (!password.value) {
    message.error("请输入主密码");
    return;
  }
  if (!selectedVault.value) {
    message.error("请先选择保险库");
    return;
  }

  loading.value = true;
  try {
    const result = await unlockVault(selectedVault.value, password.value);
    if (result.success) {
      vaultStore.unlock(selectedVault.value);
      router.push("/list");
      message.success("解锁成功");
    } else {
      message.error(result.error || "解锁失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}

// 删除保险库
function handleDeleteVault(entry: VaultEntry, e: Event) {
  e.stopPropagation();
  Modal.confirm({
    title: "删除保险库",
    icon: h(ExclamationCircleOutlined),
    content: `确定要删除保险库「${entry.name}」吗？此操作不可恢复！`,
    okText: "删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      const res = await deleteVault(entry.name);
      if (res.success) {
        message.success("保险库已删除");
        vaultList.value = vaultList.value.filter((v) => v.name !== entry.name);
        if (vaultList.value.length === 0) {
          hasVaults.value = false;
          viewMode.value = "create";
        }
      } else {
        message.error(res.error || "删除失败");
      }
    },
  });
}

// 打开新建弹窗
function openCreateModal() {
  newVaultName.value = "";
  newVaultPassword.value = "";
  newVaultConfirm.value = "";
  newVaultHint.value = "";
  createModalVisible.value = true;
}

// 导入保险库
async function openImportDialog() {
  try {
    const selected = await open({
      filters: [{ name: "保险库文件", extensions: ["bps"] }],
      multiple: false,
    });
    if (!selected) return;
    importFilePath.value = selected as string;
    // 从文件名提取默认名称
    const fileName = (selected as string).split(/[\\/]/).pop() ?? "";
    importVaultName.value = fileName.replace(/\.bps$/i, "");
    importModalVisible.value = true;
  } catch {
    // ignore
  }
}

async function handleImport() {
  if (!importVaultName.value.trim()) {
    message.error("请输入保险库名称");
    return;
  }
  importLoading.value = true;
  try {
    const res = await importVault(importFilePath.value, importVaultName.value.trim());
    if (res.success) {
      message.success("保险库导入成功");
      importModalVisible.value = false;
      vaultList.value = await listVaults();
      hasVaults.value = true;
      viewMode.value = "select";
    } else {
      message.error(res.error || "导入失败");
    }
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
              <p class="form-subtitle">输入主密码解锁</p>
            </div>

            <a-form layout="vertical" class="form-body">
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
                <div v-if="passwordStrength" class="strength-bar-wrapper">
                  <div class="strength-bar">
                    <div
                      class="strength-bar-fill"
                      :class="passwordStrength.class"
                      :style="{ width: passwordStrength.percent + '%' }"
                    />
                  </div>
                  <span :class="['strength-label', passwordStrength.class]">
                    {{ passwordStrength.text }}
                  </span>
                </div>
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

    <!-- 新建保险库弹窗 -->
    <a-modal
      v-model:open="createModalVisible"
      title="新建保险库"
      :confirm-loading="createLoading"
      @ok="handleCreate"
      @cancel="createModalVisible = false"
    >
      <a-form layout="vertical">
        <a-form-item label="保险库名称">
          <a-input
            v-model:value="newVaultName"
            placeholder="例如：个人、工作"
            autofocus
          />
        </a-form-item>
        <a-form-item label="主密码">
          <a-input-password
            v-model:value="newVaultPassword"
            placeholder="至少 8 位"
          />
          <div v-if="passwordStrength" class="strength-bar-wrapper">
            <div class="strength-bar">
              <div
                class="strength-bar-fill"
                :class="passwordStrength.class"
                :style="{ width: passwordStrength.percent + '%' }"
              />
            </div>
            <span :class="['strength-label', passwordStrength.class]">
              {{ passwordStrength.text }}
            </span>
          </div>
        </a-form-item>
        <a-form-item label="确认密码">
          <a-input-password
            v-model:value="newVaultConfirm"
            placeholder="请再次输入主密码"
          />
        </a-form-item>
        <a-form-item label="密码提示（可选）">
          <a-input
            v-model:value="newVaultHint"
            placeholder="帮助你记住密码的提示"
          />
        </a-form-item>
      </a-form>
    </a-modal>

    <!-- 导入保险库弹窗 -->
    <a-modal
      v-model:open="importModalVisible"
      title="导入保险库"
      :confirm-loading="importLoading"
      @ok="handleImport"
      @cancel="importModalVisible = false"
    >
      <a-form layout="vertical">
        <a-form-item label="源文件">
          <a-input :value="importFilePath" disabled />
        </a-form-item>
        <a-form-item label="保险库名称">
          <a-input
            v-model:value="importVaultName"
            placeholder="为导入的保险库命名"
            autofocus
            @pressEnter="handleImport"
          />
        </a-form-item>
      </a-form>
    </a-modal>
  </div>
</template>

<style scoped>
.unlock-root {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  background: var(--bg-base);
  z-index: 1000;
}

/* ========== 标题栏 ========== */
.titlebar {
  height: 40px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px 0 14px;
  flex-shrink: 0;
  user-select: none;
  border-bottom: 1px solid var(--border-frame);
  background: var(--bg-header);
}
.titlebar-left {
  display: flex;
  align-items: center;
  gap: 8px;
}
.titlebar-icon {
  font-size: 14px;
  color: var(--color-primary);
}
.titlebar-text {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  font-family: "JetBrains Mono", monospace;
  letter-spacing: 0.5px;
}
.titlebar-right {
  display: flex;
  align-items: center;
  gap: 2px;
}
.win-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 28px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: var(--radius-xs);
  font-size: 13px;
  transition: all var(--transition-fast);
}
.win-btn:hover {
  background: var(--bg-elevated);
  color: var(--text-primary);
}
.win-close:hover {
  background: var(--color-danger);
  color: #fff;
}
.win-divider {
  width: 1px;
  height: 16px;
  background: var(--border-base);
  margin: 0 6px;
}
.theme-icon {
  width: 15px;
  height: 15px;
  flex-shrink: 0;
}

/* ========== 主内容区 ========== */
.unlock-content {
  flex: 1;
  display: flex;
  overflow: hidden;
}

/* ========== 左侧品牌区 ========== */
.brand-side {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-primary-bg);
  position: relative;
  overflow: hidden;
}
.brand-side::before {
  content: "";
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 30% 50%, var(--color-primary-bg) 0%, transparent 70%);
  opacity: 0.6;
}
.brand-inner {
  position: relative;
  z-index: 1;
  text-align: center;
  padding: 40px;
}
.brand-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 80px;
  height: 80px;
  background: var(--color-primary);
  border-radius: 20px;
  margin-bottom: 24px;
  font-size: 36px;
  color: #fff;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.15);
}
.brand-title {
  font-size: 32px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 8px 0;
  font-family: "JetBrains Mono", monospace;
  letter-spacing: 1px;
}
.brand-desc {
  font-size: 15px;
  color: var(--text-tertiary);
  margin: 0 0 36px 0;
  letter-spacing: 4px;
}
.brand-features {
  display: flex;
  flex-direction: column;
  gap: 14px;
  align-items: flex-start;
  margin: 0 auto;
  max-width: 180px;
}
.feature-item {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 14px;
  color: var(--text-secondary);
}
.feature-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--color-primary);
  flex-shrink: 0;
}

/* ========== 右侧表单区 ========== */
.form-side {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 40px;
  background: var(--bg-base);
}
.form-card {
  width: 100%;
  max-width: 400px;
}
.form-header {
  margin-bottom: 28px;
  text-align: center;
}
.unlock-icon-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 56px;
  height: 56px;
  background: var(--color-primary-bg);
  border-radius: 16px;
  margin-bottom: 20px;
}
.unlock-icon {
  font-size: 24px;
  color: var(--color-primary);
}
.form-title {
  font-size: 22px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 6px 0;
}
.form-subtitle {
  font-size: 14px;
  color: var(--text-tertiary);
  margin: 0;
}
.form-body {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.form-item {
  margin-bottom: 16px;
}
.submit-btn {
  height: 44px;
  font-size: 15px;
  font-weight: 600;
  border-radius: var(--radius-md);
  margin-top: 8px;
}
.back-btn {
  height: 40px;
  margin-top: 8px;
}

/* ========== 保险库列表 ========== */
.vault-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 16px;
}
.vault-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 16px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: all var(--transition-fast);
}
.vault-item:hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-sm);
}
.vault-item-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  background: var(--color-primary-bg);
  border-radius: var(--radius-sm);
  font-size: 16px;
  color: var(--color-primary);
  flex-shrink: 0;
}
.vault-item-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.vault-item-name {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}
.vault-item-hint {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.vault-item-delete {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border: none;
  background: transparent;
  color: var(--text-disabled);
  cursor: pointer;
  border-radius: var(--radius-xs);
  font-size: 13px;
  transition: all var(--transition-fast);
  flex-shrink: 0;
}
.vault-item-delete:hover {
  background: var(--color-danger-bg);
  color: var(--color-danger);
}
.vault-actions {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.create-btn {
  height: 44px;
  font-size: 14px;
  border-style: dashed;
}

/* ========== 密码强度条 ========== */
.strength-bar-wrapper {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 8px;
}
.strength-bar {
  flex: 1;
  height: 4px;
  background: var(--bg-input);
  border-radius: 2px;
  overflow: hidden;
}
.strength-bar-fill {
  height: 100%;
  border-radius: 2px;
  transition: width 0.3s ease, background 0.3s ease;
}
.strength-bar-fill.strength-weak { background: var(--color-danger); }
.strength-bar-fill.strength-medium { background: var(--color-warning); }
.strength-bar-fill.strength-strong { background: var(--color-success); }
.strength-bar-fill.strength-very-strong { background: var(--color-primary); }
.strength-label {
  font-size: 12px;
  font-weight: 500;
  flex-shrink: 0;
}
.strength-label.strength-weak { color: var(--color-danger); }
.strength-label.strength-medium { color: var(--color-warning); }
.strength-label.strength-strong { color: var(--color-success); }
.strength-label.strength-very-strong { color: var(--color-primary); }

/* ========== 提示区 ========== */
.hint-section {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: 10px 14px;
  background: var(--bg-input);
  border-radius: var(--radius-md);
  margin-bottom: 20px;
  border: 1px solid var(--border-base);
}
.hint-icon {
  color: var(--text-tertiary);
  font-size: 14px;
}
.hint-text {
  font-size: 13px;
  color: var(--text-secondary);
}

/* ========== 响应式 ========== */
@media (max-width: 768px) {
  .brand-side { display: none; }
  .form-side { padding: 24px; }
}
</style>
