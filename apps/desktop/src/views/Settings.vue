<template>
  <div class="settings-container">
    <div class="settings-card">
      <div class="card-header">
        <button class="btn-back" @click="router.push('/list')">
          ← 返回
        </button>
        <h1 class="card-title">设置</h1>
      </div>

      <div class="settings-section">
        <h2 class="section-title">安全设置</h2>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">自动锁定时间</h3>
            <p class="setting-desc">闲置多长时间后自动锁定 vault</p>
          </div>
          <div class="setting-control">
            <select v-model="config.auto_lock_minutes" class="select-input">
              <option :value="1">1 分钟</option>
              <option :value="5">5 分钟</option>
              <option :value="10">10 分钟</option>
              <option :value="15">15 分钟</option>
              <option :value="30">30 分钟</option>
              <option :value="60">1 小时</option>
            </select>
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">剪贴板清空时间</h3>
            <p class="setting-desc">复制密码后多长时间自动清空剪贴板</p>
          </div>
          <div class="setting-control">
            <select v-model="config.clipboard_clear_seconds" class="select-input">
              <option :value="10">10 秒</option>
              <option :value="20">20 秒</option>
              <option :value="30">30 秒</option>
              <option :value="60">1 分钟</option>
              <option :value="120">2 分钟</option>
            </select>
          </div>
        </div>
      </div>

      <div class="settings-section">
        <h2 class="section-title">外观设置</h2>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">主题</h3>
            <p class="setting-desc">选择界面主题</p>
          </div>
          <div class="setting-control">
            <select v-model="config.theme" class="select-input">
              <option value="dark">深色</option>
              <option value="light">浅色</option>
              <option value="system">跟随系统</option>
            </select>
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">语言</h3>
            <p class="setting-desc">选择界面语言</p>
          </div>
          <div class="setting-control">
            <select v-model="config.language" class="select-input">
              <option value="zh">中文</option>
              <option value="en">English</option>
            </select>
          </div>
        </div>
      </div>

      <div class="settings-section">
        <h2 class="section-title">数据管理</h2>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">导出数据</h3>
            <p class="setting-desc">导出所有密码条目（JSON 格式）</p>
          </div>
          <div class="setting-control">
            <button class="btn-secondary" @click="handleExport">
              导出
            </button>
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <h3 class="setting-name">导入数据</h3>
            <p class="setting-desc">从 JSON 文件导入密码条目</p>
          </div>
          <div class="setting-control">
            <button class="btn-secondary" @click="handleImport">
              导入
            </button>
          </div>
        </div>
      </div>

      <div class="settings-section">
        <h2 class="section-title">关于</h2>

        <div class="about-info">
          <p class="about-text">byte-pass v0.1.0</p>
          <p class="about-text">本地优先的密码管理器</p>
          <p class="about-text">GitHub: <a href="https://github.com/cicbyte/byte-pass" target="_blank">cicbyte/byte-pass</a></p>
        </div>
      </div>

      <div class="form-actions">
        <button class="btn-primary" @click="handleSave">
          保存设置
        </button>
      </div>

      <div v-if="message" :class="['message', messageClass]">
        {{ message }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useRouter } from 'vue-router';
import { getConfig, updateConfig } from '@/api/vault';
import type { Config } from '@/api/vault';

const router = useRouter();

const config = ref<Config>({
  auto_lock_minutes: 5,
  clipboard_clear_seconds: 20,
  theme: 'dark',
  language: 'zh'
});

const message = ref('');
const messageClass = ref('');

onMounted(async () => {
  try {
    const result = await getConfig();
    config.value = result.config;
  } catch (e) {
    console.error('加载配置失败:', e);
  }
});

async function handleSave() {
  try {
    const result = await updateConfig(config.value);
    if (result.success) {
      showMessage('设置已保存', 'success');
    } else {
      showMessage('保存失败', 'error');
    }
  } catch (e) {
    console.error('保存配置失败:', e);
    showMessage('保存失败', 'error');
  }
}

function handleExport() {
  // TODO: 实现导出功能
  showMessage('导出功能尚未实现', 'info');
}

function handleImport() {
  // TODO: 实现导入功能
  showMessage('导入功能尚未实现', 'info');
}

function showMessage(text: string, type: string) {
  message.value = text;
  messageClass.value = `message-${type}`;
  setTimeout(() => {
    message.value = '';
  }, 3000);
}
</script>

<style scoped>
.settings-container {
  display: flex;
  justify-content: center;
  padding: 40px 20px;
  background-color: #08090a;
  min-height: 100vh;
}

.settings-card {
  background: #0f1011;
  border-radius: 12px;
  padding: 32px;
  width: 100%;
  max-width: 600px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.4);
}

.card-header {
  display: flex;
  align-items: center;
  gap: 16px;
  margin-bottom: 32px;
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

.card-title {
  font-size: 20px;
  font-weight: 600;
  color: #ffffff;
  margin: 0;
}

.settings-section {
  margin-bottom: 32px;
}

.section-title {
  font-size: 16px;
  font-weight: 600;
  color: #ffffff;
  margin: 0 0 20px 0;
  padding-bottom: 12px;
  border-bottom: 1px solid #1a1b1c;
}

.setting-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 0;
  border-bottom: 1px solid #1a1b1c;
}

.setting-item:last-child {
  border-bottom: none;
}

.setting-info {
  flex: 1;
}

.setting-name {
  font-size: 14px;
  font-weight: 500;
  color: #ffffff;
  margin: 0 0 4px 0;
}

.setting-desc {
  font-size: 12px;
  color: #8b8b8b;
  margin: 0;
}

.setting-control {
  margin-left: 20px;
}

.select-input {
  padding: 8px 12px;
  background: #1a1b1c;
  border: 1px solid #2a2b2c;
  border-radius: 6px;
  color: #ffffff;
  font-size: 13px;
  outline: none;
  cursor: pointer;
}

.select-input:focus {
  border-color: #5e6ad2;
}

.about-info {
  background: #1a1b1c;
  border-radius: 8px;
  padding: 16px;
}

.about-text {
  font-size: 13px;
  color: #8b8b8b;
  margin: 0 0 8px 0;
}

.about-text:last-child {
  margin-bottom: 0;
}

.about-text a {
  color: #5e6ad2;
  text-decoration: none;
}

.about-text a:hover {
  text-decoration: underline;
}

.form-actions {
  margin-top: 32px;
}

.btn-primary {
  width: 100%;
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

.btn-secondary {
  padding: 8px 16px;
  background: #2a2b2c;
  color: #ffffff;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
  transition: background-color 0.2s;
}

.btn-secondary:hover {
  background: #3a3b3c;
}

.message {
  margin-top: 16px;
  padding: 12px;
  border-radius: 8px;
  font-size: 13px;
  text-align: center;
}

.message-success {
  background: #52c41a20;
  color: #52c41a;
}

.message-error {
  background: #ff4d4f20;
  color: #ff4d4f;
}

.message-info {
  background: #5e6ad220;
  color: #5e6ad2;
}
</style>
