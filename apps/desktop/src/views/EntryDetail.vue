<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount, watch } from "vue";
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
import { useLayoutStore } from "@/stores/layout";
import { message, Modal } from "ant-design-vue";

const router = useRouter();
const route = useRoute();
const layout = useLayoutStore();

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
  tags: [],
});

const showPassword = ref(false);
const loading = ref(false);
const totpCode = ref("");
const totpRemaining = ref(0);

let totpInterval: ReturnType<typeof setInterval> | null = null;

onMounted(async () => {
  layout.setStatusItems([{ key: "view", text: isNew.value ? "新建条目" : "编辑条目" }]);
  if (!isNew.value) {
    await loadEntry();
  }
});

onBeforeUnmount(() => {
  if (totpInterval) {
    clearInterval(totpInterval);
    totpInterval = null;
  }
});

async function loadEntry() {
  loading.value = true;
  try {
    const result = await getEntry(entryId.value);
    const entry = result.entry;
    if (!entry) {
      message.error("条目不存在");
      return;
    }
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
  <div class="detail-view">
    <!-- 左侧操作栏 -->
    <aside class="detail-sider">
      <div class="sider-header">
        <a-button block @click="router.push('/list')">
          <template #icon><ArrowLeftOutlined /></template>
          返回列表
        </a-button>
      </div>

      <div class="sider-content">
        <a-button
          type="primary"
          block
          size="large"
          :loading="loading"
          @click="handleSave"
        >
          {{ isNew ? "创建条目" : "保存更改" }}
        </a-button>

        <a-button
          v-if="!isNew"
          block
          danger
          @click="handleDelete"
        >
          <template #icon><DeleteOutlined /></template>
          删除条目
        </a-button>
      </div>

      <!-- TOTP 显示 -->
      <div v-if="totpCode" class="totp-section">
        <div class="totp-title">TOTP 验证码</div>
        <div class="totp-code">{{ totpCode }}</div>
        <div class="totp-remaining">{{ totpRemaining }}秒后刷新</div>
        <a-button size="small" block @click="handleCopyTotp">
          <template #icon><CopyOutlined /></template>
          复制
        </a-button>
      </div>
    </aside>

    <!-- 右侧表单区 -->
    <main class="detail-content">
      <a-spin :spinning="loading">
        <div class="form-container">
          <h2 class="form-title">{{ isNew ? "新建条目" : "编辑条目" }}</h2>

          <a-form layout="vertical" @finish="handleSave">
            <a-row :gutter="16">
              <a-col :span="12">
                <a-form-item label="标题" required>
                  <a-input
                    v-model:value="form.title"
                    placeholder="例如：GitHub"
                    size="large"
                  />
                </a-form-item>
              </a-col>
              <a-col :span="12">
                <a-form-item label="分类">
                  <a-input
                    v-model:value="form.category"
                    placeholder="例如：开发、社交、邮箱"
                    size="large"
                  />
                </a-form-item>
              </a-col>
            </a-row>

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

            <a-form-item label="TOTP Secret">
              <a-input
                v-model:value="form.totp_secret"
                placeholder="Base32 格式的 TOTP secret"
                size="large"
              />
            </a-form-item>

            <a-form-item label="备注">
              <a-textarea
                v-model:value="form.note"
                placeholder="备注信息"
                :rows="4"
              />
            </a-form-item>
          </a-form>
        </div>
      </a-spin>
    </main>
  </div>
</template>

<style scoped>
.detail-view {
  display: flex;
  height: 100%;
  overflow: hidden;
  background: var(--bg-base);
}

/* 左侧操作栏 */
.detail-sider {
  display: flex;
  flex-direction: column;
  min-width: 220px;
  width: 220px;
  border-right: 1px solid var(--border-light);
  padding: var(--spacing-md);
  user-select: none;
  flex-shrink: 0;
  background: var(--bg-surface);
}

.sider-header {
  margin-bottom: var(--spacing-md);
}

.sider-content {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
}

.totp-section {
  margin-top: auto;
  background: var(--bg-input);
  border-radius: var(--radius-md);
  padding: var(--spacing-md);
  text-align: center;
}

.totp-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-tertiary);
  margin-bottom: var(--spacing-sm);
}

.totp-code {
  font-family: "JetBrains Mono", monospace;
  font-size: 28px;
  font-weight: 700;
  color: var(--color-primary);
  letter-spacing: 4px;
  margin-bottom: var(--spacing-xs);
}

.totp-remaining {
  font-size: 11px;
  color: var(--text-tertiary);
  margin-bottom: var(--spacing-md);
}

/* 右侧表单区 */
.detail-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-y: auto;
  padding: var(--spacing-xl);
}

.form-container {
  max-width: 800px;
}

.form-title {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0 0 var(--spacing-xl) 0;
}
</style>
