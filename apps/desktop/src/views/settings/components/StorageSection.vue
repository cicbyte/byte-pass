<script setup lang="ts">
/**
 * 数据分区（设置 → 数据）— byte-pass 密码管理器
 *
 * 本地数据管理：vault 文件位置、导出/导入功能
 */
import { ref, onMounted } from "vue";
import {
  FolderViewOutlined,
  ExportOutlined,
  ImportOutlined,
  LockOutlined,
} from "@ant-design/icons-vue";
import { message } from "ant-design-vue";
import { api } from "@/api";

const dataDir = ref("");

onMounted(async () => {
  try {
    dataDir.value = await api.dataDir();
  } catch {
    dataDir.value = "(未知)";
  }
});

/** 在系统文件管理器中打开当前本地数据目录 */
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

function handleExport() {
  message.info("导出功能开发中...");
}

function handleImport() {
  message.info("导入功能开发中...");
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">本地数据</h2>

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

    <div class="storage-section">
      <div class="section-head">数据导出</div>
      <p class="hint">
        导出所有密码条目为 JSON 格式文件。注意：导出的文件包含明文密码，
        请妥善保管导出文件。
      </p>
      <button class="storage-btn" @click="handleExport">
        <ExportOutlined /> 导出数据
      </button>
    </div>

    <div class="storage-section">
      <div class="section-head">数据导入</div>
      <p class="hint">
        从 JSON 文件导入密码条目。导入的数据将合并到现有数据中。
      </p>
      <button class="storage-btn" @click="handleImport">
        <ImportOutlined /> 导入数据
      </button>
    </div>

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

.storage-btn:hover {
  border-color: var(--color-primary-border);
  color: var(--color-primary);
}

.mono {
  font-family: "JetBrains Mono", monospace;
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
</style>
