<script setup lang="ts">
import { ref, computed, onMounted, h } from "vue";
import {
  TagsOutlined,
  PlusOutlined,
  EditOutlined,
  DeleteOutlined,
  ExclamationCircleOutlined,
  AppstoreOutlined,
  UnorderedListOutlined,
} from "@ant-design/icons-vue";
import {
  getEntries,
  getTags,
  createTag,
  renameTag,
  deleteTag,
} from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message, Modal } from "ant-design-vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useEntriesChanged } from "@/composables/useEntriesChanged";

const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const tagNames = ref<string[]>([]);
const loading = ref(false);

const viewMode = ref<"card" | "list">(
  (localStorage.getItem("bp-tag-view") as "card" | "list") || "card"
);
function setViewMode(mode: "card" | "list") {
  viewMode.value = mode;
  localStorage.setItem("bp-tag-view", mode);
}

// 新增/编辑弹窗
const modalVisible = ref(false);
const modalMode = ref<"create" | "edit">("create");
const modalLoading = ref(false);
const inputName = ref("");
const editTarget = ref("");

useEntriesChanged(loadData);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "标签管理" }]);
  await loadData();
});

async function loadData() {
  loading.value = true;
  try {
    const [result, tags] = await Promise.all([getEntries(), getTags()]);
    entries.value = result.entries;
    tagNames.value = tags;
  } catch (e) {
    console.error("操作失败:", e);
    // ignore
  } finally {
    loading.value = false;
  }
}

interface TagInfo {
  name: string;
  count: number;
}

const tags = computed<TagInfo[]>(() => {
  const countMap = new Map<string, number>();
  for (const e of entries.value) {
    for (const t of e.tags ?? []) {
      if (t) {
        countMap.set(t, (countMap.get(t) ?? 0) + 1);
      }
    }
  }
  return tagNames.value.map((name) => ({
    name,
    count: countMap.get(name) ?? 0,
  }));
});

// ---- 新增标签 ----
function openCreate() {
  modalMode.value = "create";
  inputName.value = "";
  editTarget.value = "";
  modalVisible.value = true;
}

// ---- 编辑标签 ----
function openEdit(name: string) {
  modalMode.value = "edit";
  inputName.value = name;
  editTarget.value = name;
  modalVisible.value = true;
}

async function handleModalOk() {
  const name = inputName.value.trim();
  if (!name) {
    message.warning("请输入标签名称");
    return;
  }

  modalLoading.value = true;
  try {
    if (modalMode.value === "create") {
      const res = await createTag(name);
      if (res.success) {
        message.success("标签已创建");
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
      const res = await renameTag(editTarget.value, name);
      if (res.success) {
        message.success("标签已重命名");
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

// ---- 删除标签 ----
function handleDelete(name: string, count: number) {
  const suffix = count > 0 ? `，${count} 条关联条目将移除该标签` : "";
  Modal.confirm({
    title: "删除标签",
    icon: h(ExclamationCircleOutlined),
    content: `确定要删除标签「${name}」${suffix}吗？`,
    okText: "删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      const res = await deleteTag(name);
      if (res.success) {
        message.success("标签已删除");
        await loadData();
      } else {
        message.error(res.error || "删除失败");
      }
    },
  });
}

</script>

<template>
  <div class="tags-page">
    <div class="page-header">
      <div class="header-info">
        <h2 class="page-title">
          <TagsOutlined class="title-icon" />
          标签管理
        </h2>
        <p class="page-desc">管理密码条目的标签，一个条目可以有多个标签</p>
      </div>
      <div class="header-actions">
        <div class="view-toggle">
          <button class="vt-btn" :class="{ active: viewMode === 'card' }" @click="setViewMode('card')" title="卡片视图"><AppstoreOutlined /></button>
          <button class="vt-btn" :class="{ active: viewMode === 'list' }" @click="setViewMode('list')" title="列表视图"><UnorderedListOutlined /></button>
        </div>
        <div class="header-stats">
          <div class="stat-item">
            <span class="stat-value">{{ tags.length }}</span>
            <span class="stat-label">标签数</span>
          </div>
          <div class="stat-item">
            <span class="stat-value">{{ entries.length }}</span>
            <span class="stat-label">总条目</span>
          </div>
        </div>
        <a-button type="primary" @click="openCreate">
          <template #icon><PlusOutlined /></template>
          新增标签
        </a-button>
      </div>
    </div>

    <a-spin :spinning="loading">
      <div class="tags-grid" :class="{ 'view-list': viewMode === 'list' }">
        <div
          v-for="tag in tags"
          :key="tag.name"
          class="tag-card"
        >
          <div class="tag-main">
            <span class="tag-name">{{ tag.name }}</span>
            <span class="tag-count">{{ tag.count }}</span>
          </div>
          <div class="tag-ops">
            <button class="tag-btn" title="编辑" @click="openEdit(tag.name)"><EditOutlined /></button>
            <button class="tag-btn danger" title="删除" @click="handleDelete(tag.name, tag.count)"><DeleteOutlined /></button>
          </div>
        </div>

        <!-- 空状态 -->
        <EmptyState
          v-if="!loading && tags.length === 0"
          :icon="TagsOutlined"
          title="还没有标签"
          description="创建标签来为密码条目添加灵活的分类标记"
          variant="page"
        />
      </div>
    </a-spin>

    <!-- 新增/编辑弹窗 -->
    <a-modal
      v-model:open="modalVisible"
      :title="modalMode === 'create' ? '新增标签' : '重命名标签'"
      :confirm-loading="modalLoading"
      @ok="handleModalOk"
      @cancel="modalVisible = false"
    >
      <a-form layout="vertical">
        <a-form-item label="标签名称">
          <a-input
            v-model:value="inputName"
            placeholder="请输入标签名称"
            maxlength="30"
            autofocus
            @pressEnter="handleModalOk"
          />
        </a-form-item>
      </a-form>
    </a-modal>
  </div>
</template>

<style scoped>
.tags-page {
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

.tags-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 8px;
}

.tag-card {
  display: flex;
  align-items: center;
  padding: 12px 16px;
  border-radius: 8px;
  background: var(--bg-elevated);
  transition: background 150ms ease;
}
.tag-card:hover { background: var(--bg-input); }

.tag-main {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.tag-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.tag-count {
  font-size: 12px;
  color: var(--text-tertiary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  flex-shrink: 0;
}

.tag-ops {
  display: flex;
  gap: 0;
  flex-shrink: 0;
  margin-left: 8px;
  opacity: 0;
  transition: opacity 120ms ease;
}
.tag-card:hover .tag-ops { opacity: 1; }
.tag-btn {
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
.tag-btn:hover { color: var(--text-primary); }
.tag-btn.danger:hover { color: var(--color-danger); }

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
.tags-grid.view-list {
  display: flex;
  flex-direction: column;
  gap: 0;
}
.tags-grid.view-list .tag-card {
  border-radius: 0;
  border-bottom: 1px solid var(--border-light);
  position: relative;
}
.tags-grid.view-list .tag-card:last-child { border-bottom: none; }
.tags-grid.view-list .tag-card:first-child { border-radius: 8px 8px 0 0; }
.tags-grid.view-list .tag-card:last-child { border-radius: 0 0 8px 8px; }
.tags-grid.view-list .tag-card:only-child { border-radius: 8px; }
.tags-grid.view-list .tag-ops {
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
.tags-grid.view-list .tag-card:hover .tag-ops { opacity: 1; }
</style>
