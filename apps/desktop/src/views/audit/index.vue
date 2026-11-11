<script setup lang="ts">
/**
 * 密码健康审计（密码组下）
 *
 * 本地报告（弱密码/重复使用/健康分）即时展示；
 * HIBP 批量泄露检查按需触发，进度经 audit:progress 事件驱动。
 * 点击问题条目可直接打开详情抽屉修复。
 */
import { ref, computed, h, onMounted, onUnmounted } from "vue";
import {
  SafetyCertificateOutlined,
  KeyOutlined,
  CopyOutlined,
  AlertOutlined,
  ReloadOutlined,
  CheckCircleOutlined,
} from "@ant-design/icons-vue";
import { getAuditReport, checkLeaks } from "@/api/vault";
import type { AuditReport, AuditItem } from "@/api/vault";
import { listen } from "@tauri-apps/api/event";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";
import EntryDetailDrawer from "@/components/entry/EntryDetailDrawer.vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useEntriesChanged } from "@/composables/useEntriesChanged";

const layout = useLayoutStore();

const report = ref<AuditReport | null>(null);
const loading = ref(false);

// HIBP 检查状态
const leakState = ref<"idle" | "running" | "done">("idle");
const leakProgress = ref({ done: 0, total: 0 });
const leaked = ref<AuditItem[]>([]);

// 点击条目 → 详情抽屉
const selectedEntryId = ref<string | null>(null);

let unlistenProgress: Promise<() => void> | null = null;
onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "健康审计" }]);
  await loadReport();
  unlistenProgress = listen<{ done: number; total: number }>("audit:progress", (e) => {
    if (e.payload) leakProgress.value = e.payload;
  });
});
onUnmounted(() => {
  unlistenProgress?.then((fn) => fn());
});

async function loadReport() {
  loading.value = true;
  try {
    report.value = await getAuditReport();
  } catch (e) {
    console.error("加载审计报告失败:", e);
  } finally {
    loading.value = false;
  }
}

// 数据在别处变更（如通过抽屉修复）时自动重审
useEntriesChanged(() => {
  loadReport();
});

async function runLeakCheck() {
  if (leakState.value === "running") return;
  leakState.value = "running";
  leakProgress.value = { done: 0, total: 0 };
  leaked.value = [];
  try {
    const res = await checkLeaks();
    if (res.error) {
      message.error(`泄露检查失败：${res.error}`);
    } else {
      leaked.value = res.leaked ?? [];
      leakState.value = "done";
      if (leaked.value.length === 0) message.success("未发现已知泄露密码");
      else message.warning(`发现 ${leaked.value.length} 个条目使用已泄露密码`);
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    if (leakState.value === "running") leakState.value = "idle";
  }
}

function openEntry(id: string) {
  selectedEntryId.value = id;
}

const scoreLevel = computed(() => {
  const s = report.value?.score ?? 100;
  if (s >= 80) return { color: "var(--color-success)", text: "良好" };
  if (s >= 50) return { color: "var(--color-warning)", text: "一般" };
  return { color: "var(--color-danger)", text: "较差" };
});

const reuseEntryCount = computed(
  () => report.value?.reused.reduce((n, g) => n + g.entries.length, 0) ?? 0
);

const allClean = computed(
  () =>
    report.value !== null &&
    report.value.weak.length === 0 &&
    report.value.reused.length === 0
);

const leakPercent = computed(() =>
  leakProgress.value.total > 0
    ? Math.round((leakProgress.value.done / leakProgress.value.total) * 100)
    : 0
);
</script>

<template>
  <div class="audit-page">
    <div class="page-header">
      <h2 class="page-title">
        <SafetyCertificateOutlined class="title-icon" />
        健康审计
      </h2>
      <a-button :icon="h(ReloadOutlined)" :loading="loading" @click="loadReport">刷新</a-button>
    </div>
    <p class="page-desc">检查弱密码、重复使用与已知泄露，点击问题条目可直接修改</p>

    <a-spin :spinning="loading">
      <!-- 统计卡片 -->
      <div v-if="report" class="stat-grid">
        <div class="stat-card">
          <span class="stat-value">{{ report.total }}</span>
          <span class="stat-label">参与审计</span>
        </div>
        <div class="stat-card">
          <span class="stat-value" :style="{ color: scoreLevel.color }">{{ report.score }}</span>
          <span class="stat-label">健康分 · {{ scoreLevel.text }}</span>
        </div>
        <div class="stat-card" :class="{ 'stat-warn': report.weak.length > 0 }">
          <span class="stat-value">{{ report.weak.length }}</span>
          <span class="stat-label">弱密码</span>
        </div>
        <div class="stat-card" :class="{ 'stat-warn': reuseEntryCount > 0 }">
          <span class="stat-value">{{ reuseEntryCount }}</span>
          <span class="stat-label">重复使用（{{ report.reused.length }} 组）</span>
        </div>
        <!-- 泄露卡片：未检查/进度/结果三态 -->
        <div class="stat-card leak-card" :class="{ 'stat-warn': leaked.length > 0 }">
          <template v-if="leakState === 'running'">
            <div class="leak-progress">
              <a-progress type="circle" :percent="leakPercent" :size="52" />
              <span class="stat-label">泄露检查 {{ leakProgress.done }}/{{ leakProgress.total }}</span>
            </div>
          </template>
          <template v-else>
            <span class="stat-value">{{ leakState === "done" ? leaked.length : "—" }}</span>
            <div class="leak-action">
              <span class="stat-label">{{ leakState === "done" ? "已泄露条目" : "HIBP 泄露检查" }}</span>
              <a-button size="small" @click="runLeakCheck">
                {{ leakState === "done" ? "重新检查" : "开始检查" }}
              </a-button>
            </div>
          </template>
        </div>
      </div>

      <!-- 全部健康 -->
      <EmptyState
        v-if="allClean && leakState !== 'running' && (leakState !== 'done' || leaked.length === 0)"
        :icon="CheckCircleOutlined"
        title="密码很健康"
        description="未发现弱密码与重复使用；可运行 HIBP 检查确认是否有已知泄露"
        variant="page"
      />

      <!-- 已泄露列表 -->
      <div v-if="leakState === 'done' && leaked.length > 0" class="section">
        <h3 class="section-title danger">
          <AlertOutlined /> 已知泄露（{{ leaked.length }}）
        </h3>
        <div class="issue-list">
          <div v-for="item in leaked" :key="item.id" class="issue-item danger" @click="openEntry(item.id)">
            <div class="issue-info">
              <span class="issue-title">{{ item.title }}</span>
              <span class="issue-user">{{ item.username }}</span>
            </div>
            <span class="issue-detail">{{ item.detail }}</span>
          </div>
        </div>
      </div>

      <!-- 弱密码 -->
      <div v-if="report && report.weak.length > 0" class="section">
        <h3 class="section-title warning"><KeyOutlined /> 弱密码（{{ report.weak.length }}）</h3>
        <div class="issue-list">
          <div v-for="item in report.weak" :key="item.id" class="issue-item warning" @click="openEntry(item.id)">
            <div class="issue-info">
              <span class="issue-title">{{ item.title }}</span>
              <span class="issue-user">{{ item.username }}</span>
            </div>
            <span class="issue-detail">{{ item.detail }}</span>
          </div>
        </div>
      </div>

      <!-- 重复使用 -->
      <div v-if="report && report.reused.length > 0" class="section">
        <h3 class="section-title warning"><CopyOutlined /> 重复使用（{{ report.reused.length }} 组）</h3>
        <div v-for="(group, gi) in report.reused" :key="gi" class="reuse-group">
          <div class="reuse-head">同一密码被 {{ group.usage }} 个条目使用</div>
          <div class="issue-list">
            <div v-for="item in group.entries" :key="item.id" class="issue-item warning" @click="openEntry(item.id)">
              <div class="issue-info">
                <span class="issue-title">{{ item.title }}</span>
                <span class="issue-user">{{ item.username }}</span>
              </div>
              <span class="issue-detail">{{ item.detail }}</span>
            </div>
          </div>
        </div>
      </div>
    </a-spin>

    <EntryDetailDrawer
      :entry-id="selectedEntryId"
      @close="selectedEntryId = null"
      @saved="loadReport"
      @deleted="loadReport"
    />
  </div>
</template>

<script lang="ts">
export default { name: "AuditView" };
</script>

<style scoped>
.audit-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
  background: var(--bg-surface);
}

.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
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
.title-icon { color: var(--color-primary); }
.page-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  margin: 4px 0 var(--spacing-lg) 0;
}

.stat-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
  gap: 12px;
  margin-bottom: var(--spacing-lg);
}
.stat-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 16px;
  border-radius: 10px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-light);
}
.stat-card.stat-warn { border-color: var(--color-warning); }
.stat-value {
  font-size: 28px;
  font-weight: 700;
  color: var(--text-primary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}
.stat-label { font-size: 12px; color: var(--text-tertiary); }
.leak-card { min-height: 92px; justify-content: center; }
.leak-action {
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-items: flex-start;
}
.leak-progress {
  display: flex;
  align-items: center;
  gap: 12px;
}

.section { margin-bottom: var(--spacing-lg); }
.section-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 8px 0;
  display: flex;
  align-items: center;
  gap: 6px;
}
.section-title.danger { color: var(--color-danger); }
.section-title.warning { color: var(--color-warning); }

.issue-list { display: flex; flex-direction: column; gap: 6px; }
.issue-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 14px;
  border-radius: 8px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-light);
  cursor: pointer;
  transition: border-color 120ms ease;
}
.issue-item:hover { border-color: var(--color-primary-border); }
.issue-item.danger { border-left: 3px solid var(--color-danger); }
.issue-item.warning { border-left: 3px solid var(--color-warning); }
.issue-info {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}
.issue-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.issue-user {
  font-size: 12px;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.issue-detail {
  font-size: 12px;
  color: var(--text-secondary);
  flex-shrink: 0;
}

.reuse-group { margin-bottom: 10px; }
.reuse-head {
  font-size: 12px;
  font-weight: 600;
  color: var(--color-warning);
  margin-bottom: 6px;
  padding-left: 2px;
}
</style>
