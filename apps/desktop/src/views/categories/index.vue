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

const router = useRouter();
const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const categoryNames = ref<string[]>([]);
const loading = ref(false);

// 新增/编辑弹窗
const modalVisible = ref(false);
const modalMode = ref<"create" | "edit">("create");
const modalLoading = ref(false);
const inputName = ref("");
const editTarget = ref("");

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
  } catch {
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
      <div class="categories-grid">
        <!-- 有分类的卡片 -->
        <div
          v-for="cat in categories"
          :key="cat.name"
          class="category-card"
        >
          <div class="card-body" @click="goToCategory(cat.name)">
            <div class="card-icon">
              <FolderOutlined />
            </div>
            <div class="card-info">
              <span class="card-name">{{ cat.name }}</span>
              <span class="card-count">{{ cat.count }} 条</span>
            </div>
            <ArrowRightOutlined class="card-arrow" />
          </div>
          <div class="card-actions">
            <button class="action-btn" title="编辑" @click.stop="openEdit(cat.name)">
              <EditOutlined />
            </button>
            <button class="action-btn danger" title="删除" @click.stop="handleDelete(cat.name, cat.count)">
              <DeleteOutlined />
            </button>
          </div>
        </div>

        <!-- 未分类 -->
        <div v-if="uncategorizedCount > 0" class="category-card uncategorized">
          <div class="card-body">
            <div class="card-icon muted">
              <FolderOutlined />
            </div>
            <div class="card-info">
              <span class="card-name">未分类</span>
              <span class="card-count">{{ uncategorizedCount }} 条</span>
            </div>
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
  font-family: "JetBrains Mono", monospace;
}

.stat-label {
  font-size: 12px;
  color: var(--text-tertiary);
}

.categories-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: var(--spacing-md);
}

.category-card {
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: var(--radius-md);
  transition: all var(--transition-fast);
  overflow: hidden;
}

.category-card:not(.uncategorized):hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-sm);
}

.category-card.uncategorized {
  opacity: 0.6;
}

.card-body {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-lg);
  cursor: pointer;
}

.category-card.uncategorized .card-body {
  cursor: default;
}

.card-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  background: var(--color-primary-bg);
  border-radius: var(--radius-sm);
  font-size: 18px;
  color: var(--color-primary);
  flex-shrink: 0;
}

.card-icon.muted {
  background: var(--bg-input);
  color: var(--text-tertiary);
}

.card-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.card-name {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.card-count {
  font-size: 12px;
  color: var(--text-tertiary);
  font-family: "JetBrains Mono", monospace;
}

.card-arrow {
  color: var(--text-disabled);
  font-size: 12px;
  flex-shrink: 0;
  transition: color var(--transition-fast);
}

.card-body:hover .card-arrow {
  color: var(--color-primary);
}

.card-actions {
  display: flex;
  border-top: 1px solid var(--border-base);
}

.action-btn {
  flex: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 36px;
  border: none;
  background: transparent;
  color: var(--text-tertiary);
  cursor: pointer;
  font-size: 13px;
  transition: all var(--transition-fast);
}

.action-btn:first-child {
  border-right: 1px solid var(--border-base);
}

.action-btn:hover {
  background: var(--bg-input);
  color: var(--color-primary);
}

.action-btn.danger:hover {
  background: var(--color-danger-bg);
  color: var(--color-danger);
}

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl) 0;
}
</style>
