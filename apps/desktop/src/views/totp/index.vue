<script setup lang="ts">
/**
 * TOTP 验证码中心
 *
 * 展示所有含 TOTP 的条目，实时刷新验证码，一键复制。
 */
import { ref, computed, onMounted, onBeforeUnmount } from "vue";
import {
  CopyOutlined,
  CheckOutlined,
  SafetyOutlined,
} from "@ant-design/icons-vue";
import { getEntries, getTotp, copyToClipboard } from "@/api/vault";
import type { Entry } from "@/api/vault";
import { useLayoutStore } from "@/stores/layout";
import { message } from "ant-design-vue";
import EmptyState from "@/components/common/EmptyState.vue";

const layout = useLayoutStore();
const entries = ref<Entry[]>([]);
const loading = ref(false);
const codes = ref<Map<string, { code: string; remaining: number }>>(new Map());
const copiedId = ref<string | null>(null);
let refreshTimer: ReturnType<typeof setInterval> | null = null;
let copyTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: "TOTP 验证码" }]);
  await loadEntries();
  refreshCodes();
  refreshTimer = setInterval(refreshCodes, 1000);
});

onBeforeUnmount(() => {
  if (refreshTimer) clearInterval(refreshTimer);
  if (copyTimer) clearTimeout(copyTimer);
});

async function loadEntries() {
  loading.value = true;
  try {
    const result = await getEntries();
    entries.value = result.entries.filter(
      (e) => !e.archived && e.totp_secret
    );
  } catch (e) {
    console.error("操作失败:", e);
    // ignore
  } finally {
    loading.value = false;
  }
}

async function refreshCodes() {
  for (const entry of entries.value) {
    try {
      const res = await getTotp(entry.totp_secret);
      if (res.code) {
        codes.value.set(entry.id, { code: res.code, remaining: res.remaining });
      }
    } catch (e) {
    console.error("操作失败:", e);
      // ignore individual failures
    }
  }
}

async function handleCopy(entry: Entry) {
  const codeData = codes.value.get(entry.id);
  if (!codeData?.code) return;
  try {
    await copyToClipboard(codeData.code, 20);
    copiedId.value = entry.id;
    message.success(`${entry.title} 验证码已复制`);
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => { copiedId.value = null; }, 2000);
  } catch (e) {
    console.error("操作失败:", e);
    message.error("复制失败");
  }
}

function formatTime(seconds: number): string {
  return `${seconds}s`;
}
</script>

<template>
  <div class="totp-page">
    <div class="page-header">
      <h2 class="page-title">
        <SafetyOutlined class="title-icon" />
        TOTP 验证码
      </h2>
      <p class="page-desc">所有已启用两步验证的条目，验证码每 30 秒自动刷新</p>
    </div>

    <a-spin :spinning="loading">
      <div class="totp-grid" v-if="entries.length > 0">
        <div
          v-for="entry in entries"
          :key="entry.id"
          class="totp-card"
          @click="handleCopy(entry)"
        >
          <div class="totp-left">
            <div class="totp-title">{{ entry.title }}</div>
            <div class="totp-user">{{ entry.username }}</div>
          </div>
          <div class="totp-right">
            <div class="totp-code" v-if="codes.get(entry.id)">
              {{ codes.get(entry.id)!.code }}
            </div>
            <div class="totp-code loading" v-else>······</div>
            <div class="totp-meta">
              <div class="totp-timer">
                <div class="totp-bar">
                  <div
                    class="totp-bar-fill"
                    :style="{ width: ((codes.get(entry.id)?.remaining ?? 0) / 30 * 100) + '%' }"
                    :class="{ urgent: (codes.get(entry.id)?.remaining ?? 0) <= 5 }"
                  />
                </div>
                <span class="totp-remaining">{{ formatTime(codes.get(entry.id)?.remaining ?? 0) }}</span>
              </div>
              <button class="totp-copy" :class="{ copied: copiedId === entry.id }" title="复制">
                <CheckOutlined v-if="copiedId === entry.id" />
                <CopyOutlined v-else />
              </button>
            </div>
          </div>
        </div>
      </div>

      <EmptyState
        v-else-if="!loading"
        :icon="SafetyOutlined"
        title="没有 TOTP 条目"
        description="在条目详情中设置 TOTP Secret 后，验证码会在这里显示"
        variant="page"
      />
    </a-spin>
  </div>
</template>

<style scoped>
.totp-page {
  padding: var(--spacing-xl);
  height: 100%;
  overflow-y: auto;
}

.page-header {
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
  color: var(--color-success);
}

.page-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  margin: 4px 0 0 0;
}

.totp-grid {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.totp-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 14px 16px;
  border-radius: 8px;
  background: var(--bg-elevated);
  cursor: pointer;
  transition: background 150ms ease;
}

.totp-card:hover {
  background: var(--bg-input);
}

.totp-left {
  flex: 1;
  min-width: 0;
}

.totp-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.totp-user {
  font-size: 12px;
  color: var(--text-tertiary);
  margin-top: 2px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.totp-right {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 6px;
  flex-shrink: 0;
}

.totp-code {
  font-family: "JetBrains Mono", monospace;
  font-size: 22px;
  font-weight: 700;
  color: var(--color-primary);
  letter-spacing: 3px;
}

.totp-code.loading {
  color: var(--text-disabled);
  font-size: 18px;
  letter-spacing: 6px;
}

.totp-meta {
  display: flex;
  align-items: center;
  gap: 8px;
}

.totp-timer {
  display: flex;
  align-items: center;
  gap: 6px;
}

.totp-bar {
  width: 40px;
  height: 3px;
  background: var(--bg-input);
  border-radius: 2px;
  overflow: hidden;
}

.totp-bar-fill {
  height: 100%;
  border-radius: 2px;
  background: var(--color-success);
  transition: width 1s linear, background 300ms ease;
}

.totp-bar-fill.urgent {
  background: var(--color-danger);
}

.totp-remaining {
  font-size: 11px;
  font-family: "JetBrains Mono", monospace;
  color: var(--text-tertiary);
  width: 24px;
  text-align: right;
}

.totp-copy {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border: none;
  background: none;
  color: var(--text-tertiary);
  cursor: pointer;
  border-radius: 4px;
  font-size: 12px;
  transition: color 120ms;
}

.totp-copy:hover {
  color: var(--text-primary);
}

.totp-copy.copied {
  color: var(--color-success);
}

</style>
