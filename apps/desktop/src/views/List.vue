<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  PlusOutlined,
  SearchOutlined,
  CopyOutlined,
  KeyOutlined,
  LockOutlined,
  SettingOutlined,
  FolderOutlined,
} from "@ant-design/icons-vue";
import { getEntries, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { message } from "ant-design-vue";

const router = useRouter();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const selectedCategory = ref("");
const loading = ref(false);

onMounted(async () => {
  await loadEntries();
});

async function loadEntries() {
  loading.value = true;
  try {
    const result = await getEntries();
    entries.value = result.entries;
  } catch (e) {
    console.error("加载条目失败:", e);
  } finally {
    loading.value = false;
  }
}

const categories = computed(() => {
  const cats = new Set(entries.value.map((e) => e.category).filter((c) => c));
  return Array.from(cats).sort();
});

const filteredEntries = computed(() => {
  let result = entries.value;

  // 按分类筛选
  if (selectedCategory.value) {
    result = result.filter((e) => e.category === selectedCategory.value);
  }

  // 按关键词搜索
  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase();
    result = result.filter(
      (e) =>
        e.title.toLowerCase().includes(query) ||
        e.username.toLowerCase().includes(query) ||
        e.url.toLowerCase().includes(query)
    );
  }

  return result;
});

async function handleCopyUsername(entry: Entry) {
  try {
    await copyToClipboard(entry.username, 20);
    message.success("用户名已复制");
  } catch (e) {
    message.error("复制失败");
  }
}

async function handleCopyPassword(entry: Entry) {
  try {
    await copyToClipboard(entry.password, 20);
    message.success("密码已复制，将在 20 秒后自动清空");
  } catch (e) {
    message.error("复制失败");
  }
}
</script>

<template>
  <div class="list-container">
    <!-- 搜索和操作栏 -->
    <div class="toolbar">
      <a-input
        v-model:value="searchQuery"
        placeholder="搜索条目..."
        class="search-input"
        size="large"
      >
        <template #prefix>
          <SearchOutlined />
        </template>
      </a-input>
      <a-button type="primary" size="large" @click="router.push('/entry/new')">
        <template #icon><PlusOutlined /></template>
        新建
      </a-button>
    </div>

    <div class="content-layout">
      <!-- 分类侧栏 -->
      <aside class="category-sidebar">
        <div class="sidebar-title">
          <FolderOutlined />
          <span>分类</span>
        </div>
        <a-menu
          v-model:selectedKeys="selectedCategory"
          mode="inline"
          :inline-collapsed="false"
        >
          <a-menu-item key="" @click="selectedCategory = ''">
            <template #icon><FolderOutlined /></template>
            全部
          </a-menu-item>
          <a-menu-item
            v-for="cat in categories"
            :key="cat"
            @click="selectedCategory = cat"
          >
            <template #icon><FolderOutlined /></template>
            {{ cat }}
          </a-menu-item>
        </a-menu>
      </aside>

      <!-- 条目列表 -->
      <main class="entries-main">
        <a-spin :spinning="loading">
          <div class="entries-grid">
            <div
              v-for="entry in filteredEntries"
              :key="entry.id"
              class="entry-card"
              @click="router.push(`/entry/${entry.id}`)"
            >
              <div class="entry-header">
                <h3 class="entry-title">{{ entry.title }}</h3>
                <div class="entry-actions">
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
                <a-tag v-if="entry.totp_secret" color="green">
                  TOTP
                </a-tag>
              </div>
            </div>

            <a-empty
              v-if="filteredEntries.length === 0"
              description="没有找到条目"
              class="empty-state"
            >
              <a-button type="primary" @click="router.push('/entry/new')">
                创建第一个条目
              </a-button>
            </a-empty>
          </div>
        </a-spin>
      </main>
    </div>
  </div>
</template>

<style scoped>
.list-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-content);
  padding: var(--spacing-xl);
  overflow: hidden;
}

.toolbar {
  display: flex;
  gap: var(--spacing-md);
  margin-bottom: var(--spacing-lg);
  flex-shrink: 0;
}

.search-input {
  flex: 1;
}

.content-layout {
  display: flex;
  gap: var(--spacing-lg);
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.category-sidebar {
  width: 220px;
  flex-shrink: 0;
  background: var(--bg-elevated);
  border-radius: var(--radius-md);
  border: 1px solid var(--border-base);
  overflow-y: auto;
}

.sidebar-title {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-md);
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  border-bottom: 1px solid var(--border-base);
}

.entries-main {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}

.entries-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: var(--spacing-md);
}

.entry-card {
  background: var(--bg-elevated);
  border-radius: var(--radius-md);
  padding: var(--spacing-lg);
  cursor: pointer;
  transition: all var(--transition-fast);
  border: 1px solid var(--border-base);
}

.entry-card:hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-md);
}

.entry-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: var(--spacing-sm);
}

.entry-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0;
}

.entry-actions {
  display: flex;
  gap: var(--spacing-xs);
}

.entry-username {
  font-size: 13px;
  color: var(--text-secondary);
  margin: 0 0 var(--spacing-md) 0;
}

.entry-footer {
  display: flex;
  gap: var(--spacing-xs);
  flex-wrap: wrap;
}

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl);
}
</style>
