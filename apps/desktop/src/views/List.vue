<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  PlusOutlined,
  SearchOutlined,
  CopyOutlined,
  KeyOutlined,
  FolderOutlined,
} from "@ant-design/icons-vue";
import { getEntries, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";

const router = useRouter();
const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const selectedCategory = ref("");
const loading = ref(false);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "密码列表" }]);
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

  if (selectedCategory.value) {
    result = result.filter((e) => e.category === selectedCategory.value);
  }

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
  <div class="list-view">
    <!-- 左侧分类栏 -->
    <aside class="list-sider">
      <div class="sider-header">
        <a-button type="primary" block @click="router.push('/entry/new')">
          <template #icon><PlusOutlined /></template>
          新建条目
        </a-button>
      </div>

      <div class="sider-content">
        <div class="sider-title">分类</div>
        <ul class="category-menu">
          <li>
            <a
              class="menu-item"
              :class="{ active: !selectedCategory }"
              @click="selectedCategory = ''"
            >
              <FolderOutlined />
              <span>全部</span>
              <span class="menu-count">{{ entries.length }}</span>
            </a>
          </li>
          <li v-for="cat in categories" :key="cat">
            <a
              class="menu-item"
              :class="{ active: selectedCategory === cat }"
              @click="selectedCategory = cat"
            >
              <FolderOutlined />
              <span>{{ cat }}</span>
            </a>
          </li>
        </ul>
      </div>
    </aside>

    <!-- 右侧内容区 -->
    <main class="list-content">
      <!-- 搜索栏 -->
      <div class="content-header">
        <a-input
          v-model:value="searchQuery"
          placeholder="搜索条目..."
          class="search-input"
        >
          <template #prefix>
            <SearchOutlined />
          </template>
        </a-input>
      </div>

      <!-- 条目列表 -->
      <div class="content-body">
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
      </div>
    </main>
  </div>
</template>

<style scoped>
.list-view {
  display: flex;
  height: 100%;
  overflow: hidden;
  background: var(--bg-base);
}

/* 左侧分类栏 */
.list-sider {
  display: flex;
  flex-direction: column;
  min-width: 220px;
  width: 220px;
  border-right: 1px solid var(--border-light);
  user-select: none;
  flex-shrink: 0;
  background: var(--bg-surface);
}

.sider-header {
  padding: var(--spacing-md);
  border-bottom: 1px solid var(--border-light);
}

.sider-content {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-sm);
}

.sider-title {
  padding: 8px 12px 14px;
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-tertiary);
}

.category-menu {
  display: flex;
  flex-direction: column;
  list-style: none;
  margin: 0;
  padding: 0;
}

.category-menu li {
  margin-bottom: 2px;
}

.menu-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  width: 100%;
  text-decoration: none;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: var(--radius-md);
  font-weight: 500;
  font-size: 13px;
  transition: all var(--transition-fast);
}

.menu-item :deep(.anticon) {
  font-size: 15px;
  opacity: 0.85;
  flex-shrink: 0;
}

.menu-item:hover {
  background: var(--bg-elevated);
  color: var(--text-primary);
}

.menu-item.active {
  background: var(--color-primary-bg);
  color: var(--color-primary);
  font-weight: 600;
}

.menu-count {
  margin-left: auto;
  font-size: 11px;
  color: var(--text-tertiary);
  background: var(--bg-input);
  padding: 1px 6px;
  border-radius: var(--radius-xs);
}

/* 右侧内容区 */
.list-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
}

.content-header {
  padding: var(--spacing-md) var(--spacing-lg);
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-surface);
}

.search-input {
  max-width: 400px;
}

.content-body {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-lg);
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
