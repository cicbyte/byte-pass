<script setup lang="ts">
/**
 * 关于分区（设置 → 关于）
 *
 * 应用信息（Logo + 名称 + 版本）+ 技术栈 + 开源链接。
 */
import { ref } from "vue";
import { GithubOutlined, SafetyCertificateOutlined } from "@ant-design/icons-vue";
import Logo from "@/components/common/Logo.vue";
import { api } from "@/api";

const version = ref("0.1.0");
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">关于</h2>

    <!-- 应用信息 -->
    <div class="storage-section about-head-section">
      <div class="about-head">
        <Logo :size="48" color="var(--color-primary)" />
        <div class="about-head-info">
          <div class="about-name">ByteLog Desktop</div>
          <div class="about-sub">v{{ version }}</div>
        </div>
      </div>
      <p class="hint">
        面向 bytelog 博客作者的写作专用桌面端——连接自部署的 bytelog 实例，聚焦文章写作与基础管理。
      </p>
    </div>

    <!-- 技术栈 -->
    <div class="storage-section">
      <div class="section-head">技术栈</div>
      <div class="about-tech-row">
        <span class="about-tech-item">Rust</span>
        <span class="about-tech-item">Tauri v2</span>
        <span class="about-tech-item">Vue 3</span>
        <span class="about-tech-item">reqwest + JWT</span>
        <span class="about-tech-item">md-editor-v3</span>
      </div>
    </div>

    <!-- 开源 -->
    <div class="storage-section about-copyright">
      <div class="about-links">
        <a class="about-link" @click="api.openUrl('https://github.com/cicbyte/byte-app')">
          <GithubOutlined /> 源代码
        </a>
        <a class="about-link" @click="api.openUrl('https://github.com/cicbyte/byte-app/blob/main/LICENSE')">
          <SafetyCertificateOutlined /> MIT License
        </a>
      </div>
      <p class="hint about-footer-hint">© 2026 ByteLog Desktop</p>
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
}
.about-sub {
  font-size: 12px;
  color: var(--text-tertiary);
  font-family: "JetBrains Mono", monospace;
}
.about-tech-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.about-tech-item {
  font-size: 12px;
  font-family: "JetBrains Mono", monospace;
  color: var(--text-secondary);
  background: var(--bg-input);
  padding: 3px 10px;
  border-radius: var(--radius-xs);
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
