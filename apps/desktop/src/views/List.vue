<template>
  <div class="list-container">
    <!-- 侧边栏 -->
    <aside class="sidebar">
      <div class="sidebar-header">
        <h2 class="app-title">byte-pass</h2>
      </div>

      <div class="category-section">
        <h3 class="section-label">分类</h3>
        <div
          v-for="cat in categories"
          :key="cat"
          :class="['category-item', { active: selectedCategory === cat }]"
          @click="selectedCategory = cat"
        >
          <span class="category-icon">📁</span>
          <span class="category-name">{{ cat }}</span>
        </div>
        <div
          :class="['category-item', { active: !selectedCategory }]"
          @click="selectedCategory = ''"
        >
          <span class="category-icon">📋</span>
          <span class="category-name">全部</span>
        </div>
      </div>

      <div class="sidebar-footer">
        <button class="btn-icon" @click="router.push('/generator')" title="密码生成器">
          🎲
        </button>
        <button class="btn-icon" @click="router.push('/settings')" title="设置">
          ⚙️
        </button>
        <button class="btn-icon" @click="handleLock" title="锁定">
          🔒
        </button>
      </div>
    </aside>

    <!-- 主内容区 -->
    <main class="main-content">
      <!-- 顶部栏 -->
      <header class="top-bar">
        <div class="search-box">
          <span class="search-icon">🔍</span>
          <input
            v-model="searchQuery"
            type="text"
            class="search-input"
            placeholder="搜索条目..."
          />
        </div>
        <button class="btn-add" @click="router.push('/entry/new')">
          + 新建
        </button>
      </header>

      <!-- 条目列表 -->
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
              <button
                class="btn-copy"
                @click.stop="handleCopyUsername(entry)"
                title="复制用户名"
              >
                👤
              </button>
              <button
                class="btn-copy"
                @click.stop="handleCopyPassword(entry)"
                title="复制密码"
              >
                📋
              </button>
            </div>
          </div>
          <p class="entry-username">{{ entry.username }}</p>
          <div class="entry-footer">
            <span class="entry-category" v-if="entry.category">
              {{ entry.category }}
            </span>
            <span class="entry-totp" v-if="entry.totp_secret">
              🔐 TOTP
            </span>
          </div>
        </div>

        <div v-if="filteredEntries.length === 0" class="empty-state">
          <p class="empty-text">没有找到条目</p>
          <button class="btn-primary" @click="router.push('/entry/new')">
            创建第一个条目
          </button>
        </div>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useRouter } from 'vue-router';
import { getEntries, lockVault, copyToClipboard } from '@/api/vault';
import type { Entry } from '@/api/vault';

const router = useRouter();

const entries = ref<Entry[]>([]);
const searchQuery = ref('');
const selectedCategory = ref('');

onMounted(async () => {
  await loadEntries();
});

async function loadEntries() {
  try {
    const result = await getEntries();
    entries.value = result.entries;
  } catch (e) {
    console.error('加载条目失败:', e);
  }
}

const categories = computed(() => {
  const cats = new Set(entries.value.map(e => e.category).filter(c => c));
  return Array.from(cats).sort();
});

const filteredEntries = computed(() => {
  let result = entries.value;

  // 按分类筛选
  if (selectedCategory.value) {
    result = result.filter(e => e.category === selectedCategory.value);
  }

  // 按关键词搜索
  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase();
    result = result.filter(e =>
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
    showNotification('用户名已复制');
  } catch (e) {
    console.error('复制失败:', e);
  }
}

async function handleCopyPassword(entry: Entry) {
  try {
    await copyToClipboard(entry.password, 20);
    showNotification('密码已复制，将在 20 秒后自动清空');
  } catch (e) {
    console.error('复制失败:', e);
  }
}

async function handleLock() {
  try {
    await lockVault();
    router.push('/unlock');
  } catch (e) {
    console.error('锁定失败:', e);
  }
}

function showNotification(message: string) {
  // TODO: 实现通知组件
  alert(message);
}
</script>

<style scoped>
.list-container {
  display: flex;
  height: 100vh;
  background-color: #08090a;
}

.sidebar {
  width: 240px;
  background: #0f1011;
  border-right: 1px solid #1a1b1c;
  display: flex;
  flex-direction: column;
}

.sidebar-header {
  padding: 20px;
  border-bottom: 1px solid #1a1b1c;
}

.app-title {
  font-size: 18px;
  font-weight: 700;
  color: #ffffff;
  margin: 0;
  font-family: 'JetBrains Mono', monospace;
}

.category-section {
  flex: 1;
  padding: 16px;
  overflow-y: auto;
}

.section-label {
  font-size: 11px;
  font-weight: 600;
  color: #666;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  margin: 0 0 12px 0;
}

.category-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 6px;
  cursor: pointer;
  transition: background-color 0.2s;
}

.category-item:hover {
  background: #1a1b1c;
}

.category-item.active {
  background: #5e6ad220;
  color: #5e6ad2;
}

.category-icon {
  font-size: 14px;
}

.category-name {
  font-size: 13px;
  color: inherit;
}

.sidebar-footer {
  padding: 16px;
  border-top: 1px solid #1a1b1c;
  display: flex;
  justify-content: space-around;
}

.btn-icon {
  background: none;
  border: none;
  font-size: 18px;
  cursor: pointer;
  padding: 8px;
  border-radius: 6px;
  transition: background-color 0.2s;
}

.btn-icon:hover {
  background: #1a1b1c;
}

.main-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.top-bar {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px 24px;
  border-bottom: 1px solid #1a1b1c;
}

.search-box {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  background: #1a1b1c;
  border-radius: 8px;
  padding: 10px 16px;
}

.search-icon {
  font-size: 14px;
}

.search-input {
  flex: 1;
  background: none;
  border: none;
  color: #ffffff;
  font-size: 14px;
  outline: none;
}

.search-input::placeholder {
  color: #555;
}

.btn-add {
  padding: 10px 20px;
  background: #5e6ad2;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.2s;
}

.btn-add:hover {
  background: #4f5bc4;
}

.entries-grid {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 16px;
  align-content: start;
}

.entry-card {
  background: #0f1011;
  border-radius: 10px;
  padding: 20px;
  cursor: pointer;
  transition: all 0.2s;
}

.entry-card:hover {
  background: #141516;
  transform: translateY(-2px);
}

.entry-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: 8px;
}

.entry-title {
  font-size: 15px;
  font-weight: 600;
  color: #ffffff;
  margin: 0;
}

.entry-actions {
  display: flex;
  gap: 4px;
}

.btn-copy {
  background: none;
  border: none;
  font-size: 14px;
  cursor: pointer;
  padding: 4px;
  border-radius: 4px;
  transition: background-color 0.2s;
}

.btn-copy:hover {
  background: #1a1b1c;
}

.entry-username {
  font-size: 13px;
  color: #8b8b8b;
  margin: 0 0 12px 0;
}

.entry-footer {
  display: flex;
  gap: 8px;
  align-items: center;
}

.entry-category {
  font-size: 11px;
  color: #5e6ad2;
  background: #5e6ad220;
  padding: 2px 8px;
  border-radius: 4px;
}

.entry-totp {
  font-size: 11px;
  color: #52c41a;
}

.empty-state {
  grid-column: 1 / -1;
  text-align: center;
  padding: 60px 20px;
}

.empty-text {
  font-size: 14px;
  color: #8b8b8b;
  margin: 0 0 20px 0;
}

.btn-primary {
  padding: 12px 24px;
  background: #5e6ad2;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.2s;
}

.btn-primary:hover {
  background: #4f5bc4;
}
</style>
