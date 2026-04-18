<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import {
  ArrowLeftOutlined,
  DeleteOutlined,
  CopyOutlined,
  EyeOutlined,
  EyeInvisibleOutlined,
  KeyOutlined,
} from "@ant-design/icons-vue";
import {
  getEntry,
  createEntry,
  updateEntry,
  deleteEntry,
  copyToClipboard,
  generatePassword,
  getTotp,
} from "@/api/vault";
import type { EntryInput } from "@/api/vault";
import { message, Modal } from "ant-design-vue";

const router = useRouter();
const route = useRoute();

const isNew = computed(() => route.params.id === "new");
const entryId = computed(() => route.params.id as string);

const form = ref<EntryInput>({
  title: "",
  username: "",
  password: "",
  url: "",
  note: "",
  totp_secret: "",
  category: "",
});

const showPassword = ref(false);
const loading = ref(false);
const totpCode = ref("");
const totpRemaining = ref(0);

let totpInterval: ReturnType<typeof setInterval> | null = null;

onMounted(async () => {
  if (!isNew.value) {
    await loadEntry();
  }
});

async function loadEntry() {
  loading.value = true;
  try {
    const result = await getEntry(entryId.value);
    const entry = result.entry;
    form.value = {
      title: entry.title,
      username: entry.username,
      password: entry.password,
      url: entry.url,
      note: entry.note,
      totp_secret: entry.totp_secret,
      category: entry.category,
    };

    if (entry.totp_secret) {
      startTotpTimer();
    }
  } catch (e) {
    console.error("加载条目失败:", e);
    message.error("加载条目失败");
  } finally {
    loading.value = false;
  }
}

function startTotpTimer() {
  if (totpInterval) {
    clearInterval(totpInterval);
  }

  updateTotp();
  totpInterval = setInterval(updateTotp, 1000);
}

async function updateTotp() {
  if (!form.value.totp_secret) return;

  try {
    const result = await getTotp(form.value.totp_secret);
    totpCode.value = result.code;
    totpRemaining.value = result.remaining;
  } catch (e) {
    console.error("获取 TOTP 失败:", e);
    totpCode.value = "错误";
  }
}

async function handleSave() {
  if (!form.value.title) {
    message.error("标题不能为空");
    return;
  }

  loading.value = true;
  try {
    if (isNew.value) {
      const result = await createEntry(form.value);
      if (result.success) {
        message.success("条目已创建");
        router.push("/list");
      } else {
        message.error(result.error || "创建失败");
      }
    } else {
      const result = await updateEntry(entryId.value, form.value);
      if (result.success) {
        message.success("条目已保存");
        router.push("/list");
      } else {
        message.error(result.error || "保存失败");
      }
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}

function handleDelete() {
  Modal.confirm({
    title: "确认删除",
    content: "确定要删除这个条目吗？此操作不可恢复。",
    okText: "删除",
    okType: "danger",
    cancelText: "取消",
    async onOk() {
      try {
        const result = await deleteEntry(entryId.value);
        if (result.success) {
          message.success("条目已删除");
          router.push("/list");
        } else {
          message.error(result.error || "删除失败");
        }
      } catch (e: any) {
        message.error(e.toString());
      }
    },
  });
}

async function handleCopy(field: "username" | "password") {
  try {
    const text = form.value[field];
    await copyToClipboard(text, 20);
    message.success(`${field === "username" ? "用户名" : "密码"}已复制`);
  } catch (e) {
    message.error("复制失败");
  }
}

async function handleCopyTotp() {
  if (!totpCode.value) return;
  try {
    await copyToClipboard(totpCode.value, 20);
    message.success("TOTP 已复制");
  } catch (e) {
    message.error("复制失败");
  }
}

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
  } catch (e) {
    message.error("生成密码失败");
  }
}

// 监听 TOTP secret 变化
watch(
  () => form.value.totp_secret,
  (newVal) => {
    if (newVal) {
      startTotpTimer();
    } else {
      if (totpInterval) {
        clearInterval(totpInterval);
        totpInterval = null;
      }
      totpCode.value = "";
      totpRemaining.value = 0;
    }
  }
);
</script>

<template>
  <div class="detail-container">
    <a-spin :spinning="loading">
      <div class="detail-card">
        <div class="card-header">
          <a-button type="text" @click="router.push('/list')">
            <template #icon><ArrowLeftOutlined /></template>
            返回
          </a-button>
          <a-button
            v-if="!isNew"
            type="text"
            danger
            @click="handleDelete"
          >
            <template #icon><DeleteOutlined /></template>
            删除
          </a-button>
        </div>

        <h2 class="section-title">
          {{ isNew ? "新建条目" : "编辑条目" }}
        </h2>

        <a-form layout="vertical" @finish="handleSave">
          <a-form-item label="标题" required>
            <a-input
              v-model:value="form.title"
              placeholder="例如：GitHub"
              size="large"
            />
          </a-form-item>

          <a-form-item label="用户名">
            <a-input
              v-model:value="form.username"
              placeholder="用户名或邮箱"
              size="large"
            >
              <template #addonAfter>
                <a-button
                  type="text"
                  size="small"
                  @click="handleCopy('username')"
                  title="复制用户名"
                >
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
                <a-button
                  type="text"
                  size="small"
                  @click="showPassword = !showPassword"
                  :title="showPassword ? '隐藏' : '显示'"
                >
                  <EyeOutlined v-if="showPassword" />
                  <EyeInvisibleOutlined v-else />
                </a-button>
                <a-button
                  type="text"
                  size="small"
                  @click="handleCopy('password')"
                  title="复制密码"
                >
                  <CopyOutlined />
                </a-button>
                <a-button
                  type="text"
                  size="small"
                  @click="handleGenerate"
                  title="生成密码"
                >
                  <KeyOutlined />
                </a-button>
              </template>
            </a-input-password>
          </a-form-item>

          <a-form-item label="URL">
            <a-input
              v-model:value="form.url"
              placeholder="https://example.com"
              size="large"
            />
          </a-form-item>

          <a-form-item label="分类">
            <a-input
              v-model:value="form.category"
              placeholder="例如：开发、社交、邮箱"
              size="large"
            />
          </a-form-item>

          <a-form-item label="TOTP Secret">
            <a-input
              v-model:value="form.totp_secret"
              placeholder="Base32 格式的 TOTP secret"
              size="large"
            >
              <template #addonAfter>
                <a-button
                  v-if="form.totp_secret"
                  type="text"
                  size="small"
                  @click="handleCopyTotp"
                  title="复制 TOTP"
                >
                  <CopyOutlined />
                </a-button>
              </template>
            </a-input>
            <div v-if="totpCode" class="totp-display">
              <span class="totp-code">{{ totpCode }}</span>
              <span class="totp-remaining">({{ totpRemaining }}秒)</span>
            </div>
          </a-form-item>

          <a-form-item label="备注">
            <a-textarea
              v-model:value="form.note"
              placeholder="备注信息"
              :rows="4"
            />
          </a-form-item>

          <a-form-item>
            <div class="form-actions">
              <a-button size="large" @click="router.push('/list')">
                取消
              </a-button>
              <a-button
                type="primary"
                html-type="submit"
                size="large"
                :loading="loading"
              >
                {{ isNew ? "创建" : "保存" }}
              </a-button>
            </div>
          </a-form-item>
        </a-form>
      </div>
    </a-spin>
  </div>
</template>

<style scoped>
.detail-container {
  display: flex;
  flex-direction: column;
  padding: var(--spacing-xl);
  background: var(--bg-content);
  height: 100%;
  overflow: hidden;
}

.detail-card {
  background: var(--bg-elevated);
  border-radius: var(--radius-lg);
  padding: var(--spacing-2xl);
  width: 100%;
  max-width: 800px;
  box-shadow: var(--shadow-lg);
  border: 1px solid var(--border-base);
  overflow-y: auto;
  flex: 1;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--spacing-lg);
}

.section-title {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 var(--spacing-xl) 0;
}

.totp-display {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-md);
  background: var(--bg-input);
  border-radius: var(--radius-md);
  margin-top: var(--spacing-sm);
}

.totp-code {
  font-family: "JetBrains Mono", monospace;
  font-size: 24px;
  font-weight: 700;
  color: var(--color-primary);
  letter-spacing: 4px;
}

.totp-remaining {
  font-size: 12px;
  color: var(--text-tertiary);
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: var(--spacing-md);
}
</style>
