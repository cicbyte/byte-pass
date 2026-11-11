<script setup lang="ts">
/**
 * 数据分区（设置 → 数据）— byte-pass 密码管理器
 *
 * 本地数据管理：vault 文件位置、导出/导入功能
 */
import { ref, computed, onMounted } from "vue";
import {
  FolderViewOutlined,
  ExportOutlined,
  ImportOutlined,
  LockOutlined,
  CheckCircleOutlined,
  FileTextOutlined,
  TableOutlined,
} from "@ant-design/icons-vue";
import { message, Modal } from "ant-design-vue";
import { api } from "@/api";
import { exportEntries, previewImport, importEntries } from "@/api/vault";
import type { ImportPreviewItem } from "@/api/vault";

const dataDir = ref("");
const exporting = ref(false);
const importing = ref(false);
const importPreview = ref<ImportPreviewItem[]>([]);
const importPath = ref("");
const importModalVisible = ref(false);
const importConfirmLoading = ref(false);

/** 可导入数（状态为 Imported 的条目） */
const importableCount = computed(() =>
  importPreview.value.filter((i) => i.status === "Imported").length
);

/** 跳过原因：后端枚举 Skipped(String) 序列化为 { Skipped: "原因" } */
function skipReason(status: ImportPreviewItem["status"]): string {
  if (typeof status === "object" && status !== null && "Skipped" in (status as Record<string, unknown>)) {
    return `跳过 · ${(status as Record<string, string>).Skipped}`;
  }
  return "跳过";
}
/** 加密导出文件的解密密码（随导入流程携带） */
const importPassword = ref("");
const passwordModalVisible = ref(false);
const passwordModalLoading = ref(false);

onMounted(async () => {
  try {
    dataDir.value = await api.dataDir();
  } catch (e) {
    console.error("操作失败:", e);
    dataDir.value = "(未知)";
  }
});

async function openDataDir() {
  if (!dataDir.value) {
    message.warning("数据目录尚未加载");
    return;
  }
  try {
    await api.openInFolder(dataDir.value);
  } catch (e: any) {
    message.error(typeof e === "string" ? e : "打开失败");
  }
}

// ==================== 导出 ====================

async function handleExport(format: "json" | "csv") {
  exporting.value = true;
  try {
    const path = await api.pickExportPath(format);
    if (!path) return;
    const res = await exportEntries(format, path);
    if (res.success) {
      message.success(`已导出 ${res.count} 条记录到 ${format.toUpperCase()}`);
    } else {
      message.error(res.error || "导出失败");
    }
  } catch (e: any) {
    message.error(typeof e === "string" ? e : "导出失败");
  } finally {
    exporting.value = false;
  }
}

// ==================== 导入 ====================

async function handleImportClick() {
  importing.value = true;
  try {
    const path = await api.pickImportFile();
    if (!path) return;
    importPath.value = path;
    importPassword.value = "";

    // 预览（不带密码；加密文件会返回"需要提供导出密码"）
    const preview = await previewImport(path);
    if (!preview.success && (preview.error || "").includes("需要提供导出密码")) {
      passwordModalVisible.value = true;
      return;
    }
    if (!preview.success || !preview.items) {
      message.error(preview.error || "无法读取文件");
      return;
    }
    if (preview.items.length === 0) {
      message.warning("文件中没有可导入的条目");
      return;
    }
    importPreview.value = preview.items;
    importModalVisible.value = true;
  } catch (e: any) {
    message.error(typeof e === "string" ? e : "导入失败");
  } finally {
    importing.value = false;
  }
}

/** 加密导出文件：输入导出密码后重试预览 */
async function retryEncryptedPreview() {
  if (!importPassword.value) {
    message.warning("请输入导出密码");
    return;
  }
  passwordModalLoading.value = true;
  try {
    const preview = await previewImport(importPath.value, importPassword.value);
    if (!preview.success || !preview.items) {
      message.error(preview.error || "解密失败，请检查密码");
      return;
    }
    if (preview.items.length === 0) {
      message.warning("文件中没有可导入的条目");
      passwordModalVisible.value = false;
      return;
    }
    importPreview.value = preview.items;
    passwordModalVisible.value = false;
    importModalVisible.value = true;
  } catch (e: any) {
    message.error(typeof e === "string" ? e : "解密失败");
  } finally {
    passwordModalLoading.value = false;
  }
}

async function confirmImport() {
  importConfirmLoading.value = true;
  try {
    const res = await importEntries(importPath.value, importPassword.value || undefined);
    if (res.success) {
      message.success(`成功导入 ${res.count} 条记录`);
      importModalVisible.value = false;
    } else {
      message.error(res.error || "导入失败");
    }
  } catch (e: any) {
    message.error(typeof e === "string" ? e : "导入失败");
  } finally {
    importConfirmLoading.value = false;
  }
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">本地数据</h2>

    <!-- Vault 文件位置 -->
    <div class="storage-section">
      <div class="section-head">Vault 文件位置</div>
      <div class="dir-row">
        <span class="field-value mono dir-path">{{ dataDir }}</span>
        <button class="storage-btn" @click="openDataDir" title="在文件管理器中打开">
          <FolderViewOutlined /> 打开目录
        </button>
      </div>
      <p class="hint">
        byte-pass 的加密 vault 文件存储在此目录。所有密码数据使用主密码加密，
        请妥善保管主密码，忘记后将无法恢复数据。
      </p>
    </div>

    <!-- 数据导出 -->
    <div class="storage-section">
      <div class="section-head">数据导出</div>
      <p class="hint">
        导出所有密码条目为文件。注意：导出的文件包含明文密码，请妥善保管。
      </p>
      <div class="btn-row">
        <button class="storage-btn" :disabled="exporting" @click="handleExport('json')">
          <FileTextOutlined /> 导出 JSON
        </button>
        <button class="storage-btn" :disabled="exporting" @click="handleExport('csv')">
          <TableOutlined /> 导出 CSV
        </button>
      </div>
    </div>

    <!-- 数据导入 -->
    <div class="storage-section">
      <div class="section-head">数据导入</div>
      <p class="hint">
        支持 byte-pass 导出文件（JSON/CSV/加密）、Chrome/Edge 浏览器密码导出（CSV）、
        Bitwarden 导出（JSON），格式自动识别。导入前预览条目，重复条目（标题+用户名一致）自动跳过。
      </p>
      <button class="storage-btn" :disabled="importing" @click="handleImportClick">
        <ImportOutlined /> 导入数据
      </button>
    </div>

    <!-- 安全提示 -->
    <div class="storage-section">
      <div class="section-head">安全提示</div>
      <div class="security-tips">
        <div class="tip-item">
          <LockOutlined class="tip-icon" />
          <span>所有密码使用 Argon2id + XChaCha20-Poly1305 加密</span>
        </div>
        <div class="tip-item">
          <LockOutlined class="tip-icon" />
          <span>主密码永不明文存储，请牢记您的主密码</span>
        </div>
        <div class="tip-item">
          <LockOutlined class="tip-icon" />
          <span>建议定期备份 vault 文件到安全位置</span>
        </div>
      </div>
    </div>

    <!-- 导入预览弹窗 -->
    <a-modal
      v-model:open="importModalVisible"
      title="导入预览"
      :confirm-loading="importConfirmLoading"
      @ok="confirmImport"
      @cancel="importModalVisible = false"
      ok-text="确认导入"
      cancel-text="取消"
    >
      <p class="import-summary">
        共发现 <strong>{{ importPreview.length }}</strong> 条记录：
        <strong>{{ importableCount }}</strong> 条将导入，
        <strong>{{ importPreview.length - importableCount }}</strong> 条跳过
      </p>
      <div class="import-list">
        <div v-for="(item, idx) in importPreview" :key="idx" class="import-item">
          <div class="import-item-info">
            <span class="import-title">{{ item.title || '(无标题)' }}</span>
            <span class="import-username">{{ item.username }}</span>
          </div>
          <CheckCircleOutlined v-if="item.status === 'Imported'" class="import-ok" />
          <span v-else class="import-skip">{{ skipReason(item.status) }}</span>
        </div>
      </div>
    </a-modal>

    <!-- 加密导出文件：输入导出密码 -->
    <a-modal
      v-model:open="passwordModalVisible"
      title="加密导出文件"
      ok-text="解密"
      cancel-text="取消"
      :confirm-loading="passwordModalLoading"
      @ok="retryEncryptedPreview"
    >
      <p class="hint" style="margin: 0 0 12px">
        该文件为加密导出格式，请输入导出时设置的密码：
      </p>
      <a-input-password
        v-model:value="importPassword"
        placeholder="导出密码"
        size="large"
        @press-enter="retryEncryptedPreview"
      />
    </a-modal>
  </section>
</template>

<style scoped>
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}

.storage-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}

.storage-section:last-child {
  border-bottom: none;
}

.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}

.dir-row {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}

.dir-path {
  flex: 1;
  min-width: 0;
  font-size: 12px;
  color: var(--text-secondary);
  background: var(--bg-input);
  padding: 6px 10px;
  border-radius: var(--radius-sm);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.storage-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 32px;
  padding: 0 14px;
  border: 1px solid var(--border-base);
  background: var(--bg-surface);
  color: var(--text-secondary);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 13px;
  transition: all var(--transition-fast);
  margin-top: 8px;
}

.storage-btn:hover:not(:disabled) {
  border-color: var(--color-primary-border);
  color: var(--color-primary);
}

.storage-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.btn-row {
  display: flex;
  gap: 8px;
}

.mono {
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin-top: 8px;
  line-height: 1.6;
}

.security-tips {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.tip-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-secondary);
}

.tip-icon {
  color: var(--color-primary);
  font-size: 14px;
}

/* 导入预览 */
.import-summary {
  font-size: 13px;
  color: var(--text-secondary);
  margin-bottom: 12px;
}

.import-list {
  max-height: 300px;
  overflow-y: auto;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-sm);
}

.import-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-light);
}

.import-item:last-child {
  border-bottom: none;
}

.import-item-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.import-title {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.import-username {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.import-ok {
  color: var(--color-success);
  font-size: 16px;
  flex-shrink: 0;
}

.import-skip {
  font-size: 12px;
  color: var(--text-disabled);
  flex-shrink: 0;
}
</style>
