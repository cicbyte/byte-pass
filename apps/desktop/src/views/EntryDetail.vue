<template>
  <div class="detail-container">
    <div class="detail-card">
      <div class="card-header">
        <button class="btn-back" @click="router.push('/list')">
          ← 返回
        </button>
        <div class="header-actions">
          <button v-if="!isNew" class="btn-delete" @click="handleDelete">
            🗑️ 删除
          </button>
        </div>
      </div>

      <form @submit.prevent="handleSave">
        <div class="form-section">
          <h2 class="section-title">{{ isNew ? '新建条目' : '编辑条目' }}</h2>

          <div class="form-group">
            <label class="form-label">标题 *</label>
            <input
              v-model="form.title"
              type="text"
              class="form-input"
              placeholder="例如：GitHub"
              required
            />
          </div>

          <div class="form-group">
            <label class="form-label">用户名</label>
            <div class="input-with-action">
              <input
                v-model="form.username"
                type="text"
                class="form-input"
                placeholder="用户名或邮箱"
              />
              <button type="button" class="btn-copy" @click="handleCopy('username')">
                📋
              </button>
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">密码</label>
            <div class="input-with-action">
              <input
                v-model="form.password"
                :type="showPassword ? 'text' : 'password'"
                class="form-input"
                placeholder="密码"
              />
              <button type="button" class="btn-toggle" @click="showPassword = !showPassword">
                {{ showPassword ? '🙈' : '👁️' }}
              </button>
              <button type="button" class="btn-copy" @click="handleCopy('password')">
                📋
              </button>
              <button type="button" class="btn-generate" @click="handleGenerate">
                🎲
              </button>
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">URL</label>
            <input
              v-model="form.url"
              type="url"
              class="form-input"
              placeholder="https://example.com"
            />
          </div>

          <div class="form-group">
            <label class="form-label">分类</label>
            <input
              v-model="form.category"
              type="text"
              class="form-input"
              placeholder="例如：开发、社交、邮箱"
            />
          </div>

          <div class="form-group">
            <label class="form-label">TOTP Secret</label>
            <div class="input-with-action">
              <input
                v-model="form.totp_secret"
                type="text"
                class="form-input"
                placeholder="Base32 格式的 TOTP secret"
              />
              <button v-if="form.totp_secret" type="button" class="btn-copy" @click="handleCopyTotp">
                📋
              </button>
            </div>
            <div v-if="totpCode" class="totp-display">
              <span class="totp-code">{{ totpCode }}</span>
              <span class="totp-remaining">({{ totpRemaining }}秒)</span>
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">备注</label>
            <textarea
              v-model="form.note"
              class="form-textarea"
              placeholder="备注信息"
              rows="4"
            ></textarea>
          </div>
        </div>

        <div class="form-actions">
          <button type="button" class="btn-secondary" @click="router.push('/list')">
            取消
          </button>
          <button type="submit" class="btn-primary">
            {{ isNew ? '创建' : '保存' }}
          </button>
        </div>
      </form>

      <div v-if="error" class="error-message">
        {{ error }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import {
  getEntry,
  createEntry,
  updateEntry,
  deleteEntry,
  copyToClipboard,
  generatePassword,
  getTotp
} from '@/api/vault';
import type { EntryInput } from '@/api/vault';

const router = useRouter();
const route = useRoute();

const isNew = computed(() => route.params.id === 'new');
const entryId = computed(() => route.params.id as string);

const form = ref<EntryInput>({
  title: '',
  username: '',
  password: '',
  url: '',
  note: '',
  totp_secret: '',
  category: ''
});

const showPassword = ref(false);
const error = ref('');
const totpCode = ref('');
const totpRemaining = ref(0);

let totpInterval: ReturnType<typeof setInterval> | null = null;

onMounted(async () => {
  if (!isNew.value) {
    await loadEntry();
  }
});

async function loadEntry() {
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
      category: entry.category
    };

    if (entry.totp_secret) {
      startTotpTimer();
    }
  } catch (e) {
    console.error('加载条目失败:', e);
    error.value = '加载条目失败';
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
    console.error('获取 TOTP 失败:', e);
    totpCode.value = '错误';
  }
}

async function handleSave() {
  error.value = '';

  if (!form.value.title) {
    error.value = '标题不能为空';
    return;
  }

  try {
    if (isNew.value) {
      const result = await createEntry(form.value);
      if (result.success) {
        router.push('/list');
      } else {
        error.value = result.error || '创建失败';
      }
    } else {
      const result = await updateEntry(entryId.value, form.value);
      if (result.success) {
        router.push('/list');
      } else {
        error.value = result.error || '保存失败';
      }
    }
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function handleDelete() {
  if (!confirm('确定要删除这个条目吗？')) return;

  try {
    const result = await deleteEntry(entryId.value);
    if (result.success) {
      router.push('/list');
    } else {
      error.value = result.error || '删除失败';
    }
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function handleCopy(field: 'username' | 'password') {
  try {
    const text = form.value[field];
    await copyToClipboard(text, 20);
    showNotification(`${field === 'username' ? '用户名' : '密码'}已复制`);
  } catch (e) {
    console.error('复制失败:', e);
  }
}

async function handleCopyTotp() {
  if (!totpCode.value) return;
  try {
    await copyToClipboard(totpCode.value, 20);
    showNotification('TOTP 已复制');
  } catch (e) {
    console.error('复制失败:', e);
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
      exclude_ambiguous: false
    });
    form.value.password = result.password;
  } catch (e) {
    console.error('生成密码失败:', e);
  }
}

function showNotification(message: string) {
  // TODO: 实现通知组件
  alert(message);
}

// 监听 TOTP secret 变化
watch(() => form.value.totp_secret, (newVal) => {
  if (newVal) {
    startTotpTimer();
  } else {
    if (totpInterval) {
      clearInterval(totpInterval);
      totpInterval = null;
    }
    totpCode.value = '';
    totpRemaining.value = 0;
  }
});
</script>

<style scoped>
.detail-container {
  display: flex;
  justify-content: center;
  padding: 40px 20px;
  background-color: #08090a;
  min-height: 100vh;
}

.detail-card {
  background: #0f1011;
  border-radius: 12px;
  padding: 32px;
  width: 100%;
  max-width: 600px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.4);
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
}

.btn-back {
  background: none;
  border: none;
  color: #8b8b8b;
  font-size: 14px;
  cursor: pointer;
  padding: 8px 12px;
  border-radius: 6px;
  transition: all 0.2s;
}

.btn-back:hover {
  background: #1a1b1c;
  color: #ffffff;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.btn-delete {
  background: #ff4d4f20;
  color: #ff4d4f;
  border: none;
  padding: 8px 16px;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-delete:hover {
  background: #ff4d4f40;
}

.section-title {
  font-size: 20px;
  font-weight: 600;
  color: #ffffff;
  margin: 0 0 24px 0;
}

.form-group {
  margin-bottom: 20px;
}

.form-label {
  display: block;
  font-size: 13px;
  font-weight: 500;
  color: #a0a0a0;
  margin-bottom: 8px;
}

.form-input,
.form-textarea {
  width: 100%;
  padding: 12px 16px;
  background: #1a1b1c;
  border: 1px solid #2a2b2c;
  border-radius: 8px;
  color: #ffffff;
  font-size: 14px;
  outline: none;
  transition: border-color 0.2s;
}

.form-input:focus,
.form-textarea:focus {
  border-color: #5e6ad2;
}

.form-input::placeholder,
.form-textarea::placeholder {
  color: #555;
}

.input-with-action {
  display: flex;
  gap: 8px;
}

.input-with-action .form-input {
  flex: 1;
}

.btn-copy,
.btn-toggle,
.btn-generate {
  background: #1a1b1c;
  border: 1px solid #2a2b2c;
  color: #ffffff;
  padding: 12px;
  border-radius: 8px;
  font-size: 14px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-copy:hover,
.btn-toggle:hover,
.btn-generate:hover {
  background: #2a2b2c;
}

.totp-display {
  margin-top: 8px;
  padding: 12px;
  background: #1a1b1c;
  border-radius: 8px;
  display: flex;
  align-items: center;
  gap: 12px;
}

.totp-code {
  font-family: 'JetBrains Mono', monospace;
  font-size: 24px;
  font-weight: 700;
  color: #5e6ad2;
  letter-spacing: 4px;
}

.totp-remaining {
  font-size: 12px;
  color: #8b8b8b;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 32px;
}

.btn-secondary {
  padding: 12px 24px;
  background: #1a1b1c;
  color: #ffffff;
  border: 1px solid #2a2b2c;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-secondary:hover {
  background: #2a2b2c;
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

.error-message {
  margin-top: 16px;
  padding: 12px;
  background: #ff4d4f20;
  color: #ff4d4f;
  border-radius: 8px;
  font-size: 13px;
  text-align: center;
}
</style>
