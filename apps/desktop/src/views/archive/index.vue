<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  InboxOutlined,
  UndoOutlined,
  CopyOutlined,
  KeyOutlined,
  SearchOutlined,
} from "@ant-design/icons-vue";
import { getArchived, toggleArchive, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";
import EntryDetailDrawer from "@/components/entry/EntryDetailDrawer.vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useEntriesChanged } from "@/composables/useEntriesChanged";

const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const loading = ref(false);
const selectedEntryId = ref<string | null>(null);

useEntriesChanged(loadEntries);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "归档" }]);
  await loadEntries();
});

async function loadEntries() {
  loading.value = true;
  try {
    const result = await getArchived();
    entries.value = result.entries;
  } catch (e) {
    console.error("加载归档条目失败:", e);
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
      e.url.toLowerCase().includes(q) ||
      e.note.toLowerCase().includes(q) ||
      e.category.toLowerCase().includes(q) ||
      (e.tags ?? []).some((t) => t.toLowerCase().includes(q))
  );
});

async function handleToggleArchive(entry: Entry) {
  try {
    const res = await toggleArchive(entry.id);
    if (res.success) {
      // 从归档列表中移除已取消归档的条目
      entries.value = entries.value.filter((e) => e.id !== entry.id);
      message.success(res.archived ? "已归档" : "已取消归档");
    }
  } catch (e) {
    console.error("操作失败:", e);
    message.error("操作失败");
  }
}

async function handleCopyUsername(entry: Entry) {
  try {
    await copyToClipboard(entry.username, 20);
    message.success("用户名已复制");
  } catch (e) {
    console.error("操作失败:", e);
    message.error("复制失败");
  }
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
  <div class="archive-page">
    <div class="page-header">
      <h2 class="page-title">
        <InboxOutlined class="title-icon" />
        归档
      </h2>
      <a-input
        v-model:value="searchQuery"
        placeholder="搜索归档..."
        class="search-input"
        allow-clear
      >
        <template #prefix>
          <SearchOutlined />
        </template>
      </a-input>
    </div>

    <a-spin :spinning="loading">
      <div class="entries-grid">
        <div
          v-for="entry in filteredEntries"
          :key="entry.id"
          class="entry-card"
          @click="selectedEntryId = entry.id"
        >
          <div class="ec-row">
            <span class="ec-title">{{ entry.title }}</span>
            <div class="ec-ops">
              <button class="ec-btn" @click.stop="handleToggleArchive(entry)" title="取消归档"><UndoOutlined /></button>
              <button class="ec-btn" @click.stop="handleCopyUsername(entry)" title="复制用户名"><CopyOutlined /></button>
              <button class="ec-btn" @click.stop="handleCopyPassword(entry)" title="复制密码"><KeyOutlined /></button>
            </div>
          </div>
          <div class="ec-sub">{{ entry.username || '\u00A0' }}</div>
          <div class="ec-tags">
            <span v-if="entry.category" class="ec-chip">{{ entry.category }}</span>
            <span v-for="tag in (entry.tags ?? []).slice(0, 2)" :key="tag" class="ec-chip">{{ tag }}</span>
          </div>
        </div>

        <EmptyState
          v-if="!loading && filteredEntries.length === 0"
          :icon="InboxOutlined"
          :title="searchQuery ? '没有匹配的归档' : '还没有归档条目'"
          :description="searchQuery ? '试试其他关键词' : '归档不常用的密码，保持列表整洁'"
          variant="page"
        />
      </div>
    </a-spin>

    <EntryDetailDrawer
      :entry-id="selectedEntryId"
      @close="selectedEntryId = null"
      @saved="loadEntries"
      @deleted="loadEntries"
    />
  </div>
</template>

<style scoped>
.archive-page {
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

.search-input {
  width: 260px;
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
  cursor: pointer;
  transition: background 150ms ease;
  opacity: 0.75;
}
.entry-card:hover { background: var(--bg-input); opacity: 1; }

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
.ec-tags {
  display: flex;
  gap: 4px;
  margin-top: 8px;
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
.ec-ops {
  display: flex;
  gap: 0;
  flex-shrink: 0;
  opacity: 0;
  transition: opacity 120ms ease;
}
.entry-card:hover .ec-ops { opacity: 1; }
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

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl) 0;
}
</style>
