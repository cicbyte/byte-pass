<script setup lang="ts">
/**
 * 偏好分区（设置 → 偏好）— F0b 占位
 *
 * 原「导入排除目录」属 core 项目扫描残留，已移除。
 * 写作偏好（默认文章类型 / 自动保存间隔等）将在 F11 / F12 填充。
 */
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">偏好</h2>
    <div class="storage-section">
      <div class="section-head">写作偏好</div>
      <p class="hint">
        写作相关偏好（默认文章类型、自动保存间隔、编辑器字号等）将在后续版本提供。
      </p>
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
</style>
