<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRoute } from "vue-router";
import {
  PlusOutlined,
  SearchOutlined,
  CopyOutlined,
  KeyOutlined,
  FolderOutlined,
  SaveOutlined,
  CloseOutlined,
  StarOutlined,
  StarFilled,
  AppstoreOutlined,
  UnorderedListOutlined,
  LockOutlined,
} from "@ant-design/icons-vue";
import { getEntries, createEntry, copyToClipboard, toggleFavorite } from "@/api/vault";
import type { Entry, EntryInput } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";
import EntryDetailDrawer from "@/components/entry/EntryDetailDrawer.vue";
import EmptyState from "@/components/common/EmptyState.vue";

const layout = useLayoutStore();
const route = useRoute();

const entries = ref<Entry[]>([]);
const searchQuery = ref("");
const selectedCategory = ref((route.query.category as string) || "");
const loading = ref(false);
const selectedEntryId = ref<string | null>(null);

// 视图模式：card（网格卡片）| list（紧凑列表），持久化到 localStorage
const viewMode = ref<"card" | "list">(
  (localStorage.getItem("bp-list-view") as "card" | "list") || "card"
);
function setViewMode(mode: "card" | "list") {
  viewMode.value = mode;
  localStorage.setItem("bp-list-view", mode);
}

// 新建条目抽屉
const drawerVisible = ref(false);
const drawerLoading = ref(false);
const newEntry = ref<EntryInput>({
  title: "",
  username: "",
  password: "",
  url: "",
  note: "",
  totp_secret: "",
  category: "",
  tags: [],
});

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
  const active = entries.value.filter((e) => !e.archived);
  const cats = new Set(active.map((e) => e.category).filter((c) => c));
  return Array.from(cats).sort();
});

const filteredEntries = computed(() => {
  let result = entries.value.filter((e) => !e.archived);

  if (selectedCategory.value) {
    result = result.filter((e) => e.category === selectedCategory.value);
  }

  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase();
    result = result.filter(
      (e) =>
        e.title.toLowerCase().includes(query) ||
        e.username.toLowerCase().includes(query) ||
        e.url.toLowerCase().includes(query) ||
        e.note.toLowerCase().includes(query) ||
        e.category.toLowerCase().includes(query) ||
        (e.tags ?? []).some((t) => t.toLowerCase().includes(query))
    );
  }

  return result;
});

function openDrawer() {
  newEntry.value = {
    title: "",
    username: "",
    password: "",
    url: "",
    note: "",
    totp_secret: "",
    category: "",
    tags: [],
  };
  drawerVisible.value = true;
}

function closeDrawer() {
  drawerVisible.value = false;
}

async function handleCreate() {
  if (!newEntry.value.title) {
    message.error("标题不能为空");
    return;
  }

  drawerLoading.value = true;
  try {
    const result = await createEntry(newEntry.value);
    if (result.success) {
      message.success("条目已创建");
      closeDrawer();
      await loadEntries();
    } else {
      message.error(result.error || "创建失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    drawerLoading.value = false;
  }
}

async function handleToggleFavorite(entry: Entry) {
  try {
    const res = await toggleFavorite(entry.id);
    if (res.success) {
      entry.favorite = res.favorite ?? !entry.favorite;
      message.success(entry.favorite ? "已收藏" : "已取消收藏");
    }
  } catch {
    message.error("操作失败");
  }
}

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
        <a-button type="primary" block @click="openDrawer">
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
              <span class="menu-count">{{ entries.filter(e => !e.archived).length }}</span>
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
        <div class="view-toggle">
          <button
            class="vt-btn"
            :class="{ active: viewMode === 'card' }"
            @click="setViewMode('card')"
            title="卡片视图"
          >
            <AppstoreOutlined />
          </button>
          <button
            class="vt-btn"
            :class="{ active: viewMode === 'list' }"
            @click="setViewMode('list')"
            title="列表视图"
          >
            <UnorderedListOutlined />
          </button>
        </div>
      </div>

      <!-- 条目列表 -->
      <div class="content-body">
        <a-spin :spinning="loading">
          <div class="entries-grid" :class="{ 'view-list': viewMode === 'list' }">
            <div
              v-for="entry in filteredEntries"
              :key="entry.id"
              class="entry-card"
              @click="selectedEntryId = entry.id"
            >
              <div class="ec-row">
                <span class="ec-title">{{ entry.title }}</span>
                <div class="ec-ops">
                  <button class="ec-btn" @click.stop="handleToggleFavorite(entry)" :title="entry.favorite ? '取消收藏' : '收藏'">
                    <StarFilled v-if="entry.favorite" class="ec-star-on" />
                    <StarOutlined v-else />
                  </button>
                  <button class="ec-btn" @click.stop="handleCopyUsername(entry)" title="复制用户名"><CopyOutlined /></button>
                  <button class="ec-btn" @click.stop="handleCopyPassword(entry)" title="复制密码"><KeyOutlined /></button>
                </div>
              </div>
              <div class="ec-sub">{{ entry.username || '\u00A0' }}</div>
              <div class="ec-tags">
                <span v-if="entry.category" class="ec-chip">{{ entry.category }}</span>
                <span v-if="entry.totp_secret" class="ec-chip">TOTP</span>
                <span v-for="tag in (entry.tags ?? []).slice(0, 2)" :key="tag" class="ec-chip">{{ tag }}</span>
              </div>
            </div>

            <EmptyState
              v-if="filteredEntries.length === 0"
              :icon="LockOutlined"
              :title="searchQuery ? '没有找到匹配的条目' : '还没有密码条目'"
              :description="searchQuery ? '试试其他关键词' : '创建你的第一个密码条目，开始安全管理密码'"
              variant="page"
            >
              <template #action>
                <a-button type="primary" @click="openDrawer">
                  创建第一个条目
                </a-button>
              </template>
            </EmptyState>
          </div>
        </a-spin>
      </div>
    </main>

    <!-- 新建条目抽屉 -->
    <a-drawer
      title="新建条目"
      :open="drawerVisible"
      @close="closeDrawer"
      :width="480"
      :bodyStyle="{ padding: '16px 24px' }"
    >
      <a-form layout="vertical">
        <a-form-item label="标题" required>
          <a-input
            v-model:value="newEntry.title"
            placeholder="例如：GitHub"
            size="large"
          />
        </a-form-item>

        <a-form-item label="用户名">
          <a-input
            v-model:value="newEntry.username"
            placeholder="用户名或邮箱"
            size="large"
          />
        </a-form-item>

        <a-form-item label="密码">
          <a-input-password
            v-model:value="newEntry.password"
            placeholder="密码"
            size="large"
          />
        </a-form-item>

        <a-form-item label="URL">
          <a-input
            v-model:value="newEntry.url"
            placeholder="https://example.com"
            size="large"
          />
        </a-form-item>

        <a-form-item label="分类">
          <a-input
            v-model:value="newEntry.category"
            placeholder="例如：开发、社交、邮箱"
            size="large"
          />
        </a-form-item>

        <a-form-item label="TOTP Secret">
          <a-input
            v-model:value="newEntry.totp_secret"
            placeholder="Base32 格式的 TOTP secret"
            size="large"
          />
        </a-form-item>

        <a-form-item label="备注">
          <a-textarea
            v-model:value="newEntry.note"
            placeholder="备注信息"
            :rows="3"
          />
        </a-form-item>
      </a-form>

      <template #footer>
        <div class="drawer-footer">
          <a-button @click="closeDrawer">
            <template #icon><CloseOutlined /></template>
            取消
          </a-button>
          <a-button
            type="primary"
            :loading="drawerLoading"
            @click="handleCreate"
          >
            <template #icon><SaveOutlined /></template>
            创建
          </a-button>
        </div>
      </template>
    </a-drawer>

    <!-- 条目详情抽屉 -->
    <EntryDetailDrawer
      :entry-id="selectedEntryId"
      @close="selectedEntryId = null"
      @saved="loadEntries"
      @deleted="loadEntries"
    />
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
  display: flex;
  align-items: center;
  gap: 12px;
}

.search-input {
  max-width: 400px;
  flex: 1;
}

.view-toggle {
  display: flex;
  gap: 2px;
  background: var(--bg-input);
  border-radius: 6px;
  padding: 2px;
  flex-shrink: 0;
}
.vt-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 26px;
  border: none;
  background: none;
  color: var(--text-tertiary);
  cursor: pointer;
  border-radius: 4px;
  font-size: 14px;
  transition: all 120ms ease;
}
.vt-btn.active {
  background: var(--bg-elevated);
  color: var(--text-primary);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}
.vt-btn:hover:not(.active) {
  color: var(--text-secondary);
}

.content-body {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-lg);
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
}
.entry-card:hover {
  background: var(--bg-input);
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
.ec-star-on { color: #fbbf24; }

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl);
}

/* 抽屉底部 */
.drawer-footer {
  display: flex;
  justify-content: flex-end;
  gap: var(--spacing-sm);
}

/* ===== 列表视图覆盖 ===== */
.entries-grid.view-list {
  display: flex;
  flex-direction: column;
  gap: 0;
}
.entries-grid.view-list .entry-card {
  position: relative;
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 10px 16px;
  border-radius: 0;
  border-bottom: 1px solid var(--border-light);
}
.entries-grid.view-list .entry-card:last-child {
  border-bottom: none;
}
.entries-grid.view-list .entry-card:first-child {
  border-radius: 8px 8px 0 0;
}
.entries-grid.view-list .entry-card:last-child {
  border-radius: 0 0 8px 8px;
}
.entries-grid.view-list .entry-card:only-child {
  border-radius: 8px;
}
.entries-grid.view-list .ec-row {
  flex: 1;
  min-width: 0;
}
.entries-grid.view-list .ec-sub {
  flex-shrink: 0;
  width: 180px;
  margin-top: 0;
  text-align: right;
}
.entries-grid.view-list .ec-tags {
  margin-top: 0;
  flex-shrink: 0;
}
/* 操作按钮浮到卡片最右侧 */
.entries-grid.view-list .ec-ops {
  position: absolute;
  right: 16px;
  top: 50%;
  transform: translateY(-50%);
  background: var(--bg-input);
  border-radius: 6px;
  padding: 2px;
  opacity: 0;
  transition: opacity 120ms ease;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.12);
}
.entries-grid.view-list .entry-card:hover .ec-ops {
  opacity: 1;
}
</style>
