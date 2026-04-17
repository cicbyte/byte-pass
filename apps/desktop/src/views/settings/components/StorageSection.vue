<script setup lang="ts">
/**
 * 数据分区（设置 → 数据）— ByteLog Desktop 语义
 *
 * 薄客户端本地只存少量缓存与壁纸；业务数据（文章/分类/标签/媒体）在远程 bytelog 实例。
 * 此分区仅展示本地数据目录 + 打开定位。（备份/恢复/更改目录等 core 残留已移除）
 */
import { ref, onMounted } from "vue";
import { FolderViewOutlined } from "@ant-design/icons-vue";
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
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">本地数据</h2>

    <div class="storage-section">
      <div class="section-head">本地数据目录</div>
      <div class="dir-row">
        <span class="field-value mono dir-path">{{ dataDir }}</span>
        <button class="storage-btn" @click="openDataDir" title="在文件管理器中打开">
          <FolderViewOutlined /> 打开目录
        </button>
      </div>
      <p class="hint">
        ByteLog Desktop 本地缓存与壁纸存放目录。业务数据（文章 / 分类 / 标签 / 媒体）存储在远程 bytelog 实例，
        连接配置见「连接」分区（F1）。
      </p>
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
</style>
