<script setup lang="ts">
/**
 * 同步分区（设置 → 同步）
 *
 * 局域网同步：桌面端作为服务器，移动端配对后拉取/推送保险库。
 */
import { ref, onMounted } from "vue";
import {
  SyncOutlined,
  ApiOutlined,
  CopyOutlined,
  QrcodeOutlined,
} from "@ant-design/icons-vue";
import QrcodeVue from "qrcode.vue";
import {
  startSync,
  stopSync,
  getSyncStatus,
  getPairingQR,
} from "@/api/vault";
import type { SyncStatus, PairingQR } from "@/api/vault";
import { message } from "ant-design-vue";

const status = ref<SyncStatus | null>(null);
const pairing = ref<PairingQR | null>(null);
const loading = ref(false);

onMounted(async () => {
  await refresh();
});

async function refresh() {
  loading.value = true;
  try {
    status.value = await getSyncStatus();
    if (status.value?.running) {
      pairing.value = await getPairingQR();
    } else {
      pairing.value = null;
    }
  } catch (e) {
    console.error("获取同步状态失败:", e);
  } finally {
    loading.value = false;
  }
}

async function handleToggle() {
  loading.value = true;
  try {
    if (status.value?.running) {
      await stopSync();
      message.success("同步服务器已停止");
    } else {
      const s = await startSync(8765);
      if (s) {
        message.success(`同步服务器已启动 (${s.local_ip}:${s.port})`);
      } else {
        message.error("启动失败");
      }
    }
    await refresh();
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}

async function copyPairingKey() {
  if (!pairing.value) return;
  // 从 QR 数据中提取 key 参数
  const url = new URL(pairing.value.qr_data.replace("bp-sync://pair?", "http://pair?"));
  const key = url.searchParams.get("key") ?? "";
  if (key) {
    await navigator.clipboard.writeText(key);
    message.success("配对密钥已复制");
  }
}

async function copyPairingText() {
  if (!pairing.value) return;
  // 复制完整配对串：移动端粘贴后自动填入 IP/端口/密钥
  await navigator.clipboard.writeText(pairing.value.qr_data);
  message.success("配对串已复制，在移动端密钥框粘贴即可");
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">局域网同步</h2>

    <!-- 服务器控制 -->
    <div class="sync-section">
      <div class="section-head">服务器</div>
      <div class="server-row">
        <div class="server-info">
          <div class="server-status">
            <span
              class="status-dot"
              :class="{ running: status?.running }"
            />
            <span>{{ status?.running ? '运行中' : '已停止' }}</span>
          </div>
          <div v-if="status?.running" class="server-detail">
            {{ status.local_ip }}:{{ status.port }}
            <span v-if="status.vault_name" class="vault-tag">
              {{ status.vault_name }}
            </span>
          </div>
        </div>
        <a-switch
          :checked="status?.running ?? false"
          :loading="loading"
          @change="handleToggle"
        />
      </div>
      <p class="hint">
        开启后，在同一局域网的移动端（byte-pass App）可配对并同步保险库。
        保险库数据始终端到端加密传输。
      </p>
    </div>

    <!-- 配对信息（服务器运行时显示） -->
    <div v-if="status?.running && pairing" class="sync-section">
      <div class="section-head">配对</div>

      <div class="pairing-grid">
        <!-- QR 码 -->
        <div class="qr-wrap">
          <QrcodeVue
            :value="pairing.qr_data"
            :size="180"
            level="M"
            render-as="svg"
            class="qr-code"
          />
          <p class="qr-hint">移动端扫码配对</p>
        </div>

        <!-- 手动配对信息 -->
        <div class="pairing-info">
          <div class="pairing-row">
            <span class="pairing-label">IP</span>
            <code class="pairing-value">{{ pairing.host }}</code>
          </div>
          <div class="pairing-row">
            <span class="pairing-label">端口</span>
            <code class="pairing-value">{{ pairing.port }}</code>
          </div>
          <div class="pairing-row">
            <span class="pairing-label">核对码</span>
            <code class="pairing-value code">{{ pairing.code }}</code>
          </div>
          <div class="pairing-actions">
            <a-button size="small" @click="copyPairingText">
              <template #icon><CopyOutlined /></template>
              复制配对串
            </a-button>
            <a-button size="small" @click="copyPairingKey">
              <template #icon><CopyOutlined /></template>
              仅复制密钥
            </a-button>
          </div>
        </div>
      </div>
    </div>

    <!-- 已配对设备 -->
    <div v-if="status?.paired_devices?.length" class="sync-section">
      <div class="section-head">已配对设备</div>
      <div
        v-for="d in status.paired_devices"
        :key="d.device_id"
        class="device-row"
      >
        <ApiOutlined class="device-icon" />
        <span>{{ d.device_name }}</span>
        <span class="device-time">
          {{ new Date(d.paired_at * 1000).toLocaleString() }}
        </span>
      </div>
    </div>

    <!-- 未运行时的提示 -->
    <div v-if="!status?.running" class="sync-section">
      <a-empty
        description="服务器未运行，开启开关后显示配对二维码"
        :image-style="{ height: '48px' }"
      />
    </div>
  </section>
</template>

<script lang="ts">
export default { name: "SyncSection" };
</script>

<style scoped>
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}

.sync-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}
.sync-section:last-child { border-bottom: none; }

.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}

.server-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.server-status {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.status-dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--text-disabled);
}
.status-dot.running {
  background: var(--color-success);
  box-shadow: 0 0 6px var(--color-success);
}

.server-detail {
  margin-top: 4px;
  font-size: 13px;
  color: var(--text-tertiary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.vault-tag {
  margin-left: 8px;
  padding: 1px 8px;
  border-radius: 8px;
  background: var(--color-primary-bg);
  color: var(--color-primary);
  font-size: 11px;
}

.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin: 8px 0 0;
  line-height: 1.6;
}

.pairing-grid {
  display: flex;
  gap: 24px;
  align-items: flex-start;
}

.qr-wrap {
  text-align: center;
}
.qr-code {
  background: #fff;
  padding: 12px;
  border-radius: 8px;
}
.qr-hint {
  margin: 8px 0 0;
  font-size: 12px;
  color: var(--text-tertiary);
}

.pairing-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.pairing-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.pairing-actions {
  display: flex;
  gap: 8px;
  margin-top: 2px;
}
.pairing-label {
  font-size: 12px;
  color: var(--text-tertiary);
  width: 50px;
  flex-shrink: 0;
}
.pairing-value {
  font-size: 13px;
  color: var(--text-primary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}
.pairing-value.code {
  font-size: 16px;
  letter-spacing: 4px;
  color: var(--color-primary);
  font-weight: 700;
}

.device-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  font-size: 13px;
  color: var(--text-primary);
}
.device-icon {
  color: var(--color-primary);
  font-size: 15px;
}
.device-time {
  margin-left: auto;
  font-size: 11px;
  color: var(--text-tertiary);
}
</style>
