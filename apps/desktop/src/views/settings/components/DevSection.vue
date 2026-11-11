<script setup lang="ts">
/**
 * 开发者工具（设置 → 开发）
 *
 * 打开控制台、查看数据目录等开发者工具。
 */
import { CodeOutlined, FolderViewOutlined } from "@ant-design/icons-vue";
import { ref, onMounted } from "vue";
import { api } from "@/api";

const dataDir = ref("");

onMounted(async () => {
  try {
    dataDir.value = await api.dataDir();
  } catch (e) {
    console.error("操作失败:", e);
    dataDir.value = "(未知)";
  }
});

function openConsole() {
  // Tauri v2 打开开发者工具
  // 通过 invoke 调用 Rust 命令打开 devtools
  import("@tauri-apps/api/core").then(({ invoke }) => {
    invoke("open_devtools").catch(() => {
      // 如果没有 open_devtools 命令，尝试其他方式
      console.log("请在开发模式下使用 Ctrl+Shift+I 打开控制台");
    });
  });
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">开发者工具</h2>

    <div class="dev-section">
      <div class="section-head">控制台</div>
      <p class="hint">打开开发者控制台，查看日志和调试信息。</p>
      <button class="dev-btn" @click="openConsole">
        <CodeOutlined /> 打开控制台
      </button>
    </div>

    <div class="dev-section">
      <div class="section-head">数据目录</div>
      <p class="hint">保险库文件和配置存储位置。</p>
      <div class="dir-row">
        <span class="field-value mono dir-path">{{ dataDir }}</span>
        <button class="dev-btn" @click="api.openInFolder(dataDir)" title="在文件管理器中打开">
          <FolderViewOutlined /> 打开目录
        </button>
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

.dev-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}

.dev-section:last-child {
  border-bottom: none;
}

.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}

.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin-top: 8px;
  line-height: 1.6;
}

.dev-btn {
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

.dev-btn:hover {
  border-color: var(--color-primary-border);
  color: var(--color-primary);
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

.mono {
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}
</style>
