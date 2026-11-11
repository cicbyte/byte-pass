<script setup lang="ts">
import { ref, computed, onMounted, h } from "vue";
import { useRouter } from "vue-router";
import {
  FolderOutlined,
  DatabaseOutlined,
  PlusOutlined,
  EditOutlined,
  DeleteOutlined,
  ArrowRightOutlined,
  ExclamationCircleOutlined,
  AppstoreOutlined,
  UnorderedListOutlined,
} from "@ant-design/icons-vue";
import {
  getEntries,
  getCategories,
  createCategory,
  renameCategory,
  deleteCategory,
} from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message, Modal } from "ant-design-vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useEntriesChanged } from "@/composables/useEntriesChanged";

const router = useRouter();
const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const categoryNames = ref<string[]>([]);
const loading = ref(false);

const viewMode = ref<"card" | "list">(
  (localStorage.getItem("bp-cat-view") as "card" | "list") || "card"
);
function setViewMode(mode: "card" | "list") {
  viewMode.value = mode;
  localStorage.setItem("bp-cat-view", mode);
}

// 新增/编辑弹窗
const modalVisible = ref(false);
const modalMode = ref<"create" | "edit">("create");
const modalLoading = ref(false);
const inputName = ref("");
const editTarget = ref("");

useEntriesChanged(loadData);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "分类管理" }]);
  await loadData();
});

async function loadData() {
  loading.value = true;
  try {
    const [result, cats] = await Promise.all([getEntries(), getCategories()]);
    entries.value = result.entries;
    categoryNames.value = cats;
  } catch (e) {
    console.error("操作失败:", e);
    // ignore
  } finally {
    loading.value = false;
  }
}

interface CategoryInfo {
  name: string;
  count: number;
}

const categories = computed<CategoryInfo[]>(() => {
  const countMap = new Map<string, number>();
  for (const e of entries.value) {
    if (e.category) {
      countMap.set(e.category, (countMap.get(e.category) ?? 0) + 1);
    }
  }
  return categoryNames.value.map((name) => ({
    name,
    count: countMap.get(name) ?? 0,
  }));
});

const uncategorizedCount = computed(
  () => entries.value.filter((e) => !e.category).length
);

function goToCategory(cat: string) {
  router.push({ path: "/list", query: { category: cat } });
}

// ---- 新增分类 ----
function openCreate() {
  modalMode.value = "create";
  inputName.value = "";
  editTarget.value = "";
  modalVisible.value = true;
}

// ---- 编辑分类 ----
function openEdit(name: string) {
  modalMode.value = "edit";
  inputName.value = name;
  editTarget.value = name;
  modalVisible.value = true;
}

async function handleModalOk() {
  const name = inputName.value.trim();
  if (!name) {
    message.warning("请输入分类名称");
    return;
  }

  modalLoading.value = true;
  try {
    if (modalMode.value === "create") {
      const res = await createCategory(name);
      if (res.success) {
        message.success("分类已创建");
        modalVisible.value = false;
        await loadData();
      } else {
        message.error(res.error || "创建失败");
      }
    } else {
      if (name === editTarget.value) {
        modalVisible.value = false;
        return;
      }
      const res = await renameCategory(editTarget.value, name);
      if (res.success) {
        message.success("分类已重命名");
        modalVisible.value = false;
        await loadData();
      } else {
        message.error(res.error || "重命名失败");
      }
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    modalLoading.value = false;
  }
}

// ---- 删除分类 ----
function handleDelete(name: string, count: number) {
  const suffix = count > 0 ? `，${count} 条关联条目的分类将被清空` : "";
  Modal.confirm({
    title: "删除分类",
    icon: h(ExclamationCircleOutlined),
    content: `确定要删除分类「${name}」${suffix}吗？`,
    okText: "删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      const res = await deleteCategory(name);
      if (res.success) {
        message.success("分类已删除");
        await loadData();
      } else {
        message.error(res.error || "删除失败");
      }
    },
  });
}
</script>

<template>
  <div class="categories-page">
    <div class="page-header">
      <div class="header-info">
        <h2 class="page-title">
          <DatabaseOutlined class="title-icon" />
          分类管理
        </h2>
        <p class="page-desc">管理密码条目的分类，点击分类可跳转到对应列表</p>
      </div>
      <div class="header-actions">
        <div class="view-toggle">
          <button class="vt-btn" :class="{ active: viewMode === 'card' }" @click="setViewMode('card')" title="卡片视图"><AppstoreOutlined /></button>
          <button class="vt-btn" :class="{ active: viewMode === 'list' }" @click="setViewMode('list')" title="列表视图"><UnorderedListOutlined /></button>
        </div>
        <div class="header-stats">
          <div class="stat-item">
            <span class="stat-value">{{ categories.length }}</span>
            <span class="stat-label">分类数</span>
          </div>
          <div class="stat-item">
            <span class="stat-value">{{ entries.length }}</span>
            <span class="stat-label">总条目</span>
          </div>
        </div>
        <a-button type="primary" @click="openCreate">
          <template #icon><PlusOutlined /></template>
          新增分类
        </a-button>
      </div>
    </div>

    <a-spin :spinning="loading">
      <div class="categories-grid" :class="{ 'view-list': viewMode === 'list' }">
        <div
          v-for="cat in categories"
          :key="cat.name"
          class="cat-card"
        >
          <div class="cat-main" @click="goToCategory(cat.name)">
            <span class="cat-name">{{ cat.name }}</span>
            <span class="cat-count">{{ cat.count }}</span>
          </div>
          <div class="cat-ops">
            <button class="cat-btn" title="编辑" @click.stop="openEdit(cat.name)"><EditOutlined /></button>
            <button class="cat-btn danger" title="删除" @click.stop="handleDelete(cat.name, cat.count)"><DeleteOutlined /></button>
          </div>
        </div>

        <div v-if="uncategorizedCount > 0" class="cat-card muted">
          <div class="cat-main">
            <span class="cat-name">未分类</span>
            <span class="cat-count">{{ uncategorizedCount }}</span>
          </div>
        </div>

        <!-- 空状态 -->
        <EmptyState
          v-if="!loading && categories.length === 0 && uncategorizedCount === 0"
          :icon="FolderOutlined"
          title="还没有分类"
          description="添加密码条目后，可以按分类组织管理"
          variant="page"
        />
      </div>
    </a-spin>

    <!-- 新增/编辑弹窗 -->
    <a-modal
      v-model:open="modalVisible"
      :title="modalMode === 'create' ? '新增分类' : '重命名分类'"
      :confirm-loading="modalLoading"
      @ok="handleModalOk"
      @cancel="modalVisible = false"
    >
      <a-form layout="vertical">
        <a-form-item label="分类名称">
          <a-input
            v-model:value="inputName"
            placeholder="请输入分类名称"
            maxlength="50"
            autofocus
            @pressEnter="handleModalOk"
          />
        </a-form-item>
      </a-form>
    </a-modal>
  </div>
</template>

<script lang="ts">
export default { name: "CategoriesView" };
</script>

<style scoped>
.categories-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
  /* 与设置页一致的半透明面板底：标题/卡片/空状态统一承托，壁纸隐现 */
  background: var(--bg-surface);
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  margin-bottom: var(--spacing-xl);
}

.header-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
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
  color: var(--color-primary);
}

.page-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  margin: 0;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-xl);
}

.header-stats {
  display: flex;
  gap: var(--spacing-lg);
}

.stat-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
}

.stat-value {
  font-size: 22px;
  font-weight: 700;
  color: var(--text-primary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.stat-label {
  font-size: 12px;
  color: var(--text-tertiary);
}

.categories-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 8px;
}

.cat-card {
  display: flex;
  align-items: center;
  padding: 12px 16px;
  border-radius: 8px;
  background: var(--bg-elevated);
  transition: background 150ms ease;
}
.cat-card:hover { background: var(--bg-input); }
.cat-card.muted { opacity: 0.5; }

.cat-main {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  cursor: pointer;
}
.cat-card.muted .cat-main { cursor: default; }

.cat-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cat-count {
  font-size: 12px;
  color: var(--text-tertiary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  flex-shrink: 0;
}

.cat-ops {
  display: flex;
  gap: 0;
  flex-shrink: 0;
  margin-left: 8px;
  opacity: 0;
  transition: opacity 120ms ease;
}
.cat-card:hover .cat-ops { opacity: 1; }
.cat-btn {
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
.cat-btn:hover { color: var(--text-primary); }
.cat-btn.danger:hover { color: var(--color-danger); }

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl) 0;
}

/* 视图切换 */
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
.vt-btn:hover:not(.active) { color: var(--text-secondary); }

/* 列表视图 */
.categories-grid.view-list {
  display: flex;
  flex-direction: column;
  gap: 0;
}
.categories-grid.view-list .cat-card {
  border-radius: 0;
  border-bottom: 1px solid var(--border-light);
}
.categories-grid.view-list .cat-card:last-child { border-bottom: none; }
.categories-grid.view-list .cat-card:first-child { border-radius: 8px 8px 0 0; }
.categories-grid.view-list .cat-card:last-child { border-radius: 0 0 8px 8px; }
.categories-grid.view-list .cat-card:only-child { border-radius: 8px; }
.categories-grid.view-list .cat-ops {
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
.categories-grid.view-list .cat-card {
  position: relative;
}
.categories-grid.view-list .cat-card:hover .cat-ops { opacity: 1; }
</style>
