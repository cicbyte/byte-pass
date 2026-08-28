<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  DeleteOutlined,
  UndoOutlined,
  CopyOutlined,
  KeyOutlined,
  SearchOutlined,
  ClearOutlined,
} from "@ant-design/icons-vue";
import { getTrash, restoreEntry, purgeEntry, emptyTrash, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message, Modal } from "ant-design-vue";
import { h } from "vue";
import { ExclamationCircleOutlined } from "@ant-design/icons-vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useEntriesChanged } from "@/composables/useEntriesChanged";

const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const loading = ref(false);

useEntriesChanged(loadEntries);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "回收站" }]);
  await loadEntries();
});

async function loadEntries() {
  loading.value = true;
  try {
    entries.value = await getTrash();
  } catch (e) {
    console.error("加载回收站失败:", e);
  } finally {
    loading.value = false;
  }
}

const filteredEntries = computed(() => {
  if (!searchQuery.value) return entries.value;
  const q = searchQuery.value.toLowerCase();
  return entries.value.filter(
    (e) =>
      e.title.toLowerCase().includes(q) ||
      e.username.toLowerCase().includes(q) ||
      e.url.toLowerCase().includes(q)
  );
});

function formatDeletedAt(ts?: number | null): string {
  if (!ts) return "";
  const d = new Date(ts * 1000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")} ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

async function handleRestore(entry: Entry) {
  try {
    const res = await restoreEntry(entry.id);
    if (res.success) {
      entries.value = entries.value.filter((e) => e.id !== entry.id);
      message.success(`「${entry.title}」已恢复`);
    } else {
      message.error(res.error || "恢复失败");
    }
  } catch (e) {
    console.error("操作失败:", e);
    message.error("恢复失败");
  }
}

function handlePurge(entry: Entry) {
  Modal.confirm({
    title: "彻底删除",
    icon: h(ExclamationCircleOutlined),
    content: `「${entry.title}」将被永久删除，无法恢复。确定吗？`,
    okText: "彻底删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      const res = await purgeEntry(entry.id);
      if (res.success) {
        entries.value = entries.value.filter((e) => e.id !== entry.id);
        message.success("已彻底删除");
      } else {
        message.error(res.error || "删除失败");
      }
    },
  });
}

function handleEmpty() {
  if (entries.value.length === 0) return;
  Modal.confirm({
    title: "清空回收站",
    icon: h(ExclamationCircleOutlined),
    content: `回收站中的 ${entries.value.length} 个条目将被永久删除，无法恢复。确定吗？`,
    okText: "清空",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      const res = await emptyTrash();
      if (res.success) {
        entries.value = [];
        message.success(`已清空回收站（${res.count} 条）`);
      } else {
        message.error(res.error || "清空失败");
      }
    },
  });
}

async function handleCopyPassword(entry: Entry) {
  try {
    await copyToClipboard(entry.password, 20);
    message.success("密码已复制，将在 20 秒后自动清空");
  } catch (e) {
    console.error("操作失败:", e);
    message.error("复制失败");
  }
}
</script>

<template>
  <div class="trash-page">
    <div class="page-header">
      <h2 class="page-title">
        <DeleteOutlined class="title-icon" />
        回收站
        <span v-if="entries.length" class="title-count">{{ entries.length }}</span>
      </h2>
      <div class="header-actions">
        <a-input
          v-model:value="searchQuery"
          placeholder="搜索回收站..."
          class="search-input"
          allow-clear
        >
          <template #prefix>
            <SearchOutlined />
          </template>
        </a-input>
        <a-button
          v-if="entries.length"
          danger
          :icon="h(ClearOutlined)"
          @click="handleEmpty"
        >
          清空回收站
        </a-button>
      </div>
    </div>

    <a-spin :spinning="loading">
      <div class="entries-grid">
        <div v-for="entry in filteredEntries" :key="entry.id" class="entry-card">
          <div class="ec-row">
            <span class="ec-title">{{ entry.title }}</span>
            <div class="ec-ops">
              <button class="ec-btn restore" @click.stop="handleRestore(entry)" title="恢复"><UndoOutlined /></button>
              <button class="ec-btn" @click.stop="handleCopyPassword(entry)" title="复制密码"><KeyOutlined /></button>
              <button class="ec-btn danger" @click.stop="handlePurge(entry)" title="彻底删除"><DeleteOutlined /></button>
            </div>
          </div>
          <div class="ec-sub">{{ entry.username || '\u00A0' }}</div>
          <div class="ec-meta">
            <span v-if="entry.category" class="ec-chip">{{ entry.category }}</span>
            <span v-if="entry.deleted_at" class="ec-deleted-at">
              删除于 {{ formatDeletedAt(entry.deleted_at) }}
            </span>
          </div>
        </div>

        <EmptyState
          v-if="!loading && filteredEntries.length === 0"
          :icon="DeleteOutlined"
          :title="searchQuery ? '没有匹配的条目' : '回收站是空的'"
          :description="searchQuery ? '试试其他关键词' : '删除的条目会进入回收站，可随时恢复'"
          variant="page"
        />
      </div>
    </a-spin>
  </div>
</template>

<script lang="ts">
export default { name: "TrashView" };
</script>

<style scoped>
.trash-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
  /* 与设置页一致的半透明面板底：标题/卡片/空状态统一承托，壁纸隐现 */
  background: var(--bg-surface);
}

.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: var(--spacing-xl);
}

.page-title {
  font-size: 20px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0;
  display: flex;
  align-items: center;
  gap: 8px;
}

.title-icon {
  color: var(--text-tertiary);
}

.title-count {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-tertiary);
  background: var(--bg-input);
  border-radius: 10px;
  padding: 1px 8px;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}

.search-input {
  width: 240px;
}

.entries-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 8px;
}

.entry-card {
  padding: 14px 16px;
  border-radius: 8px;
  background: var(--bg-elevated);
  opacity: 0.75;
}

.ec-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.ec-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ec-sub {
  font-size: 12px;
  color: var(--text-tertiary);
  margin-top: 2px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ec-meta {
  display: flex;
  gap: 8px;
  margin-top: 8px;
  align-items: center;
  flex-wrap: wrap;
}
.ec-chip {
  font-size: 11px;
  color: var(--text-tertiary);
  background: var(--bg-input);
  padding: 0 7px;
  border-radius: 3px;
  line-height: 20px;
}
.ec-deleted-at {
  font-size: 11px;
  color: var(--text-tertiary);
  opacity: 0.8;
}
.ec-ops {
  display: flex;
  gap: 0;
  flex-shrink: 0;
}
.ec-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 26px;
  height: 26px;
  border: none;
  background: none;
  color: var(--text-tertiary);
  cursor: pointer;
  border-radius: 4px;
  font-size: 13px;
  transition: color 100ms ease;
}
.ec-btn:hover { color: var(--text-primary); }
.ec-btn.restore:hover { color: var(--color-success); }
.ec-btn.danger:hover { color: var(--color-danger); }
</style>
