<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  StarOutlined,
  StarFilled,
  CopyOutlined,
  KeyOutlined,
  SearchOutlined,
} from "@ant-design/icons-vue";
import { getFavorites, toggleFavorite, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";
import EntryDetailDrawer from "@/components/entry/EntryDetailDrawer.vue";
import EmptyState from "@/components/common/EmptyState.vue";

const router = useRouter();
const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const loading = ref(false);
const selectedEntryId = ref<string | null>(null);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "收藏夹" }]);
  await loadEntries();
});

async function loadEntries() {
  loading.value = true;
  try {
    const result = await getFavorites();
    entries.value = result.entries.filter((e) => !e.archived);
  } catch {
    // ignore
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

async function handleToggleFavorite(entry: Entry) {
  try {
    const res = await toggleFavorite(entry.id);
    if (res.success) {
      // 从列表中移除已取消收藏的条目
      entries.value = entries.value.filter((e) => e.id !== entry.id);
      message.success(res.favorite ? "已收藏" : "已取消收藏");
    }
  } catch {
    message.error("操作失败");
  }
}

async function handleCopyUsername(entry: Entry) {
  try {
    await copyToClipboard(entry.username, 20);
    message.success("用户名已复制");
  } catch {
    message.error("复制失败");
  }
}

async function handleCopyPassword(entry: Entry) {
  try {
    await copyToClipboard(entry.password, 20);
    message.success("密码已复制，将在 20 秒后自动清空");
  } catch {
    message.error("复制失败");
  }
}
</script>

<template>
  <div class="favorites-page">
    <div class="page-header">
      <h2 class="page-title">
        <StarOutlined class="title-icon" />
        收藏夹
      </h2>
      <a-input
        v-model:value="searchQuery"
        placeholder="搜索收藏..."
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
          <div class="entry-header">
            <h3 class="entry-title">{{ entry.title }}</h3>
            <div class="entry-actions">
              <a-button
                type="text"
                size="small"
                @click.stop="handleToggleFavorite(entry)"
                title="取消收藏"
              >
                <template #icon><StarFilled style="color: #faad14" /></template>
              </a-button>
              <a-button
                type="text"
                size="small"
                @click.stop="handleCopyUsername(entry)"
                title="复制用户名"
              >
                <template #icon><CopyOutlined /></template>
              </a-button>
              <a-button
                type="text"
                size="small"
                @click.stop="handleCopyPassword(entry)"
                title="复制密码"
              >
                <template #icon><KeyOutlined /></template>
              </a-button>
            </div>
          </div>
          <p class="entry-username">{{ entry.username }}</p>
          <div class="entry-footer">
            <a-tag v-if="entry.category" color="blue">
              {{ entry.category }}
            </a-tag>
            <a-tag v-for="tag in (entry.tags ?? [])" :key="tag" color="purple">
              {{ tag }}
            </a-tag>
          </div>
        </div>

        <EmptyState
          v-if="!loading && filteredEntries.length === 0"
          :icon="StarOutlined"
          :title="searchQuery ? '没有匹配的收藏' : '还没有收藏条目'"
          :description="searchQuery ? '试试其他关键词' : '为常用密码添加收藏，方便快速访问'"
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
.favorites-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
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
  color: #faad14;
}

.search-input {
  width: 260px;
}

.entries-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: var(--spacing-md);
}

.entry-card {
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: var(--radius-md);
  padding: var(--spacing-lg);
  cursor: pointer;
  transition: all var(--transition-fast);
}

.entry-card:hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-sm);
}

.entry-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  margin-bottom: 6px;
}

.entry-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}

.entry-actions {
  display: flex;
  gap: 2px;
  flex-shrink: 0;
}

.entry-username {
  font-size: 13px;
  color: var(--text-tertiary);
  margin: 0 0 var(--spacing-sm) 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.entry-footer {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl) 0;
}
</style>
