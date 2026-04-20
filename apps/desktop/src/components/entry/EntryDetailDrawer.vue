<script setup lang="ts">
/**
 * 条目详情抽屉（从密码列表弹出，替代页面跳转）
 */
import { ref, watch, onBeforeUnmount } from "vue";
import {
  DeleteOutlined,
  CopyOutlined,
  EyeOutlined,
  EyeInvisibleOutlined,
  KeyOutlined,
  StarFilled,
  StarOutlined,
  QrcodeOutlined,
  InboxOutlined,
  UndoOutlined,
} from "@ant-design/icons-vue";
import QrcodeVue from "qrcode.vue";
import {
  getEntry,
  updateEntry,
  deleteEntry,
  copyToClipboard,
  generatePassword,
  getTotp,
  toggleFavorite,
  toggleArchive,
} from "@/api/vault";
import type { EntryInput } from "@/api/vault";
import { message, Modal } from "ant-design-vue";

const props = defineProps<{
  entryId: string | null;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "saved"): void;
  (e: "deleted"): void;
}>();

const visible = ref(false);
const loading = ref(false);
const showPassword = ref(false);
const isFavorite = ref(false);
const isArchived = ref(false);

const form = ref<EntryInput>({
  title: "",
  username: "",
  password: "",
  url: "",
  note: "",
  totp_secret: "",
  category: "",
  tags: [],
});

const totpCode = ref("");
const totpRemaining = ref(0);
let totpInterval: ReturnType<typeof setInterval> | null = null;

watch(
  () => props.entryId,
  async (id) => {
    if (id) {
      visible.value = true;
      await loadEntry(id);
    } else {
      visible.value = false;
    }
  }
);

function onClose() {
  visible.value = false;
  stopTotpTimer();
  emit("close");
}

async function loadEntry(id: string) {
  loading.value = true;
  try {
    const result = await getEntry(id);
    const entry = result.entry;
    form.value = {
      title: entry.title,
      username: entry.username,
      password: entry.password,
      url: entry.url,
      note: entry.note,
      totp_secret: entry.totp_secret,
      category: entry.category,
      tags: entry.tags ?? [],
    };
    isFavorite.value = entry.favorite;
    isArchived.value = entry.archived;
    if (entry.totp_secret) {
      startTotpTimer();
    }
  } catch {
    message.error("加载条目失败");
  } finally {
    loading.value = false;
  }
}

// TOTP
function startTotpTimer() {
  stopTotpTimer();
  updateTotp();
  totpInterval = setInterval(updateTotp, 1000);
}

function stopTotpTimer() {
  if (totpInterval) {
    clearInterval(totpInterval);
    totpInterval = null;
  }
  totpCode.value = "";
  totpRemaining.value = 0;
}

async function updateTotp() {
  if (!form.value.totp_secret) return;
  try {
    const result = await getTotp(form.value.totp_secret);
    totpCode.value = result.code;
    totpRemaining.value = result.remaining;
  } catch {
    totpCode.value = "错误";
  }
}

onBeforeUnmount(() => stopTotpTimer());

// 保存
async function handleSave() {
  if (!form.value.title) {
    message.error("标题不能为空");
    return;
  }
  if (!props.entryId) return;
  loading.value = true;
  try {
    const result = await updateEntry(props.entryId, form.value);
    if (result.success) {
      message.success("已保存");
      emit("saved");
    } else {
      message.error(result.error || "保存失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}

// 删除
function handleDelete() {
  if (!props.entryId) return;
  Modal.confirm({
    title: "确认删除",
    content: "确定要删除这个条目吗？此操作不可恢复。",
    okText: "删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      try {
        const result = await deleteEntry(props.entryId!);
        if (result.success) {
          message.success("已删除");
          emit("deleted");
          onClose();
        } else {
          message.error(result.error || "删除失败");
        }
      } catch (e: any) {
        message.error(e.toString());
      }
    },
  });
}

// 收藏
async function handleToggleFavorite() {
  if (!props.entryId) return;
  try {
    const res = await toggleFavorite(props.entryId);
    if (res.success) {
      isFavorite.value = res.favorite ?? !isFavorite.value;
      message.success(isFavorite.value ? "已收藏" : "已取消收藏");
      emit("saved");
    }
  } catch {
    message.error("操作失败");
  }
}

// 归档
async function handleToggleArchive() {
  if (!props.entryId) return;
  try {
    const res = await toggleArchive(props.entryId);
    if (res.success) {
      isArchived.value = res.archived ?? !isArchived.value;
      message.success(isArchived.value ? "已归档" : "已取消归档");
      emit("saved");
    }
  } catch {
    message.error("操作失败");
  }
}

// 复制
async function handleCopy(field: "username" | "password") {
  try {
    await copyToClipboard(form.value[field], 20);
    message.success(`${field === "username" ? "用户名" : "密码"}已复制`);
  } catch {
    message.error("复制失败");
  }
}

async function handleCopyTotp() {
  if (!totpCode.value) return;
  try {
    await copyToClipboard(totpCode.value, 20);
    message.success("TOTP 已复制");
  } catch {
    message.error("复制失败");
  }
}

// 生成密码
async function handleGenerate() {
  try {
    const result = await generatePassword(20, {
      length: 20,
      use_lowercase: true,
      use_uppercase: true,
      use_digits: true,
      use_symbols: true,
      exclude_ambiguous: false,
    });
    form.value.password = result.password;
    message.success("密码已生成");
  } catch {
    message.error("生成密码失败");
  }
}

// 二维码
const qrVisible = ref(false);

// tags
const tagInput = ref("");
function addTag() {
  const tag = tagInput.value.trim();
  if (tag && !form.value.tags.includes(tag)) {
    form.value.tags.push(tag);
  }
  tagInput.value = "";
}
function removeTag(tag: string) {
  form.value.tags = form.value.tags.filter((t) => t !== tag);
}
</script>

<template>
  <a-drawer
    :open="visible"
    :title="form.title || '条目详情'"
    :width="520"
    :bodyStyle="{ padding: '16px 24px' }"
    @close="onClose"
  >
    <template #extra>
      <div class="drawer-actions">
        <a-button
          size="small"
          @click="handleToggleFavorite"
          :title="isFavorite ? '取消收藏' : '收藏'"
        >
          <template #icon>
            <StarFilled v-if="isFavorite" style="color: #faad14" />
            <StarOutlined v-else />
          </template>
        </a-button>
        <a-button
          size="small"
          @click="handleToggleArchive"
          :title="isArchived ? '取消归档' : '归档'"
        >
          <template #icon>
            <UndoOutlined v-if="isArchived" style="color: var(--color-warning)" />
            <InboxOutlined v-else />
          </template>
        </a-button>
      </div>
    </template>

    <a-spin :spinning="loading">
      <a-form layout="vertical">
        <a-row :gutter="16">
          <a-col :span="12">
            <a-form-item label="标题">
              <a-input v-model:value="form.title" placeholder="例如：GitHub" size="large" />
            </a-form-item>
          </a-col>
          <a-col :span="12">
            <a-form-item label="分类">
              <a-input v-model:value="form.category" placeholder="例如：开发、社交" size="large" />
            </a-form-item>
          </a-col>
        </a-row>

        <a-form-item label="用户名">
          <a-input v-model:value="form.username" placeholder="用户名或邮箱" size="large">
            <template #addonAfter>
              <a-button type="text" size="small" @click="handleCopy('username')" title="复制用户名">
                <CopyOutlined />
              </a-button>
            </template>
          </a-input>
        </a-form-item>

        <a-form-item label="密码">
          <a-input-password
            v-model:value="form.password"
            :visible="showPassword"
            placeholder="密码"
            size="large"
          >
            <template #addonAfter>
              <a-button type="text" size="small" @click="showPassword = !showPassword" :title="showPassword ? '隐藏' : '显示'">
                <EyeOutlined v-if="showPassword" />
                <EyeInvisibleOutlined v-else />
              </a-button>
              <a-button type="text" size="small" @click="handleCopy('password')" title="复制密码">
                <CopyOutlined />
              </a-button>
              <a-button type="text" size="small" @click="handleGenerate" title="生成密码">
                <KeyOutlined />
              </a-button>
              <a-button type="text" size="small" @click="qrVisible = true" title="显示二维码">
                <QrcodeOutlined />
              </a-button>
            </template>
          </a-input-password>
        </a-form-item>

        <a-form-item label="URL">
          <a-input v-model:value="form.url" placeholder="https://example.com" size="large" />
        </a-form-item>

        <a-form-item label="TOTP Secret">
          <a-input v-model:value="form.totp_secret" placeholder="Base32 格式" size="large" />
        </a-form-item>

        <!-- TOTP 显示 -->
        <div v-if="totpCode" class="totp-block">
          <div class="totp-row">
            <span class="totp-label">TOTP 验证码</span>
            <span class="totp-code">{{ totpCode }}</span>
            <span class="totp-remaining">{{ totpRemaining }}s</span>
            <a-button size="small" @click="handleCopyTotp">
              <template #icon><CopyOutlined /></template>
            </a-button>
          </div>
        </div>

        <!-- 标签 -->
        <a-form-item label="标签">
          <div class="tags-input">
            <a-tag
              v-for="tag in form.tags"
              :key="tag"
              closable
              color="purple"
              @close="removeTag(tag)"
            >
              {{ tag }}
            </a-tag>
            <a-input
              v-model:value="tagInput"
              size="small"
              placeholder="添加标签"
              style="width: 100px"
              @pressEnter="addTag"
              @blur="addTag"
            />
          </div>
        </a-form-item>

        <a-form-item label="备注">
          <a-textarea v-model:value="form.note" placeholder="备注信息" :rows="3" />
        </a-form-item>
      </a-form>
    </a-spin>

    <template #footer>
      <div class="drawer-footer">
        <a-button danger @click="handleDelete">
          <template #icon><DeleteOutlined /></template>
          删除
        </a-button>
        <div class="footer-right">
          <a-button @click="onClose">取消</a-button>
          <a-button type="primary" :loading="loading" @click="handleSave">保存</a-button>
        </div>
      </div>
    </template>
  </a-drawer>

  <!-- 二维码弹窗 -->
  <a-modal
    v-model:open="qrVisible"
    title="密码二维码"
    :footer="null"
    centered
    width="320px"
  >
    <div class="qr-wrap">
      <QrcodeVue
        v-if="form.password"
        :value="form.password"
        :size="240"
        level="M"
        render-as="svg"
      />
      <p class="qr-hint">使用手机扫描二维码复制密码</p>
    </div>
  </a-modal>
</template>

<style scoped>
.drawer-actions {
  display: flex;
  gap: 4px;
}

.drawer-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.footer-right {
  display: flex;
  gap: 8px;
}

.totp-block {
  background: var(--bg-input);
  border-radius: var(--radius-md);
  padding: 12px;
  margin-bottom: 16px;
}

.totp-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.totp-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-tertiary);
  flex-shrink: 0;
}

.totp-code {
  font-family: "JetBrains Mono", monospace;
  font-size: 22px;
  font-weight: 700;
  color: var(--color-primary);
  letter-spacing: 3px;
  flex: 1;
}

.totp-remaining {
  font-size: 11px;
  color: var(--text-tertiary);
  font-family: "JetBrains Mono", monospace;
}

.tags-input {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
}

.qr-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 16px 0;
}

.qr-hint {
  margin-top: 12px;
  font-size: 12px;
  color: var(--text-tertiary);
  text-align: center;
}
</style>
