<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import {
  FolderOutlined,
  DatabaseOutlined,
  ArrowRightOutlined,
} from "@ant-design/icons-vue";
import { getEntries } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";

const router = useRouter();
const layout = useLayoutStore();

const entries = ref<Entry[]>([]);
const loading = ref(false);

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "分类管理" }]);
  await loadEntries();
});

async function loadEntries() {
  loading.value = true;
  try {
    const result = await getEntries();
    entries.value = result.entries;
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
  const map = new Map<string, number>();
  for (const e of entries.value) {
    if (e.category) {
      map.set(e.category, (map.get(e.category) ?? 0) + 1);
    }
  }
  return Array.from(map.entries())
    .map(([name, count]) => ({ name, count }))
    .sort((a, b) => a.name.localeCompare(b.name));
});

const uncategorizedCount = computed(
  () => entries.value.filter((e) => !e.category).length
);

function goToCategory(cat: string) {
  router.push({ path: "/list", query: { category: cat } });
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
    </div>

    <a-spin :spinning="loading">
      <div class="categories-grid">
        <!-- 有分类的卡片 -->
        <div
          v-for="cat in categories"
          :key="cat.name"
          class="category-card"
          @click="goToCategory(cat.name)"
        >
          <div class="card-body">
            <div class="card-icon">
              <FolderOutlined />
            </div>
            <div class="card-info">
              <span class="card-name">{{ cat.name }}</span>
              <span class="card-count">{{ cat.count }} 条</span>
            </div>
            <ArrowRightOutlined class="card-arrow" />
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
        <a-empty
          v-if="!loading && categories.length === 0 && uncategorizedCount === 0"
          description="暂无条目数据"
          class="empty-state"
        />
      </div>
    </a-spin>
  </div>
</template>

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
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: var(--spacing-md);
}

.category-card {
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: all var(--transition-fast);
}

.category-card:hover {
  border-color: var(--color-primary);
  box-shadow: var(--shadow-sm);
  transform: translateY(-1px);
}

.category-card.uncategorized {
  cursor: default;
  opacity: 0.6;
}

.category-card.uncategorized:hover {
  border-color: var(--border-base);
  box-shadow: none;
  transform: none;
}

.card-body {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-lg);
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

.category-card:hover .card-arrow {
  color: var(--color-primary);
}

.empty-state {
  grid-column: 1 / -1;
  padding: var(--spacing-2xl) 0;
}
</style>
