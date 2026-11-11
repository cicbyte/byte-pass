<script setup lang="ts">
/**
 * 关于分区（设置 → 关于）
 *
 * 应用信息（Logo + 名称 + 版本）+ 技术栈 + 开源链接。
 */
import { ref } from "vue";
import { GithubOutlined, SafetyCertificateOutlined, LockOutlined } from "@ant-design/icons-vue";
import { api } from "@/api";

const version = ref("0.1.0");
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">关于</h2>

    <!-- 应用信息 -->
    <div class="storage-section about-head-section">
      <div class="about-head">
        <div class="about-logo">
          <LockOutlined />
        </div>
        <div class="about-head-info">
          <div class="about-name">byte-pass</div>
          <div class="about-sub">v{{ version }}</div>
        </div>
      </div>
      <p class="hint">
        本地优先的密码管理器——完全离线、零知识，主密码派生密钥后本地加密存储，不依赖任何云账号。
      </p>
    </div>

    <!-- 技术栈 -->
    <div class="storage-section">
      <div class="section-head">技术栈</div>
      <div class="about-tech-row">
        <span class="about-tech-item">Rust</span>
        <span class="about-tech-item">Tauri v2</span>
        <span class="about-tech-item">Vue 3</span>
        <span class="about-tech-item">Argon2id</span>
        <span class="about-tech-item">XChaCha20-Poly1305</span>
      </div>
    </div>

    <!-- 安全特性 -->
    <div class="storage-section">
      <div class="section-head">安全特性</div>
      <div class="security-features">
        <div class="feature-item">
          <span class="feature-icon">🔒</span>
          <span>Argon2id 密钥派生（抗 GPU、抗 side-channel）</span>
        </div>
        <div class="feature-item">
          <span class="feature-icon">🔐</span>
          <span>XChaCha20-Poly1305 加密（AEAD 提供完整性）</span>
        </div>
        <div class="feature-item">
          <span class="feature-icon">🛡️</span>
          <span>zeroize 安全擦除（锁定时清除内存）</span>
        </div>
        <div class="feature-item">
          <span class="feature-icon">📁</span>
          <span>fd-lock 文件锁（防并发写入损坏）</span>
        </div>
      </div>
    </div>

    <!-- 开源 -->
    <div class="storage-section about-copyright">
      <div class="about-links">
        <a class="about-link" @click="api.openUrl('https://github.com/cicbyte/byte-pass')">
          <GithubOutlined /> 源代码
        </a>
        <a class="about-link" @click="api.openUrl('https://github.com/cicbyte/byte-pass/blob/main/LICENSE')">
          <SafetyCertificateOutlined /> MIT License
        </a>
      </div>
      <p class="hint about-footer-hint">© 2026 byte-pass</p>
    </div>
  </section>
</template>

<style scoped>
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}
.storage-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}
.storage-section:last-child {
  border-bottom: none;
}
.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}
.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin-top: 8px;
  line-height: 1.6;
}

.about-head-section {
  padding-bottom: var(--spacing-md);
}

.about-head {
  display: flex;
  align-items: center;
  gap: 14px;
  margin-bottom: 12px;
}

.about-logo {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 48px;
  height: 48px;
  background: var(--color-primary-bg);
  border-radius: var(--radius-md);
  font-size: 24px;
  color: var(--color-primary);
}

.about-head-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.about-name {
  font-size: 20px;
  font-weight: 700;
  color: var(--text-primary);
  letter-spacing: -0.3px;
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.about-sub {
  font-size: 12px;
  color: var(--text-tertiary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.about-tech-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.about-tech-item {
  font-size: 12px;
  font-family: var(--font-mono, "JetBrains Mono", monospace);
  color: var(--text-secondary);
  background: var(--bg-input);
  padding: 3px 10px;
  border-radius: var(--radius-xs);
}

.security-features {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.feature-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-secondary);
}

.feature-icon {
  font-size: 14px;
}

.about-links {
  display: flex;
  gap: var(--spacing-md);
  margin-bottom: 8px;
}

.about-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--color-primary);
  text-decoration: none;
  cursor: pointer;
  transition: opacity var(--transition-fast);
}

.about-link:hover {
  opacity: 0.75;
}

.about-copyright {
  border-bottom: none;
}

.about-footer-hint {
  margin: 0;
}
</style>
