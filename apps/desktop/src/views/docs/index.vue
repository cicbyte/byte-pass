<template>
  <div class="docs-view">
    <iframe
      v-if="ready"
      :src="frameSrc"
      class="docs-frame"
      title="CICBYTE 文档"
    />
    <div v-else class="docs-empty">
      <a-empty :description="hint" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'

// VitePress 构建产物部署在 public/docs/（vite build 拷到 dist/docs/），同源加载。
// base 配置为 /docs/，iframe 指向 /docs/ 即加载 index.html。
const ready = ref(false)
const frameSrc = ref('about:blank')
const hint = ref('文档加载中…')

onMounted(async () => {
  // 探测 /docs/index.html 是否存在；未构建时给出清晰提示而非空白 iframe
  try {
    const res = await fetch('/docs/index.html')
    if (res.ok) {
      frameSrc.value = '/docs/'
      ready.value = true
    } else {
      hint.value = '文档未构建：请在 apps/desktop 下运行 pnpm docs:build'
    }
  } catch {
    hint.value = '文档加载失败：请先运行 pnpm docs:build'
  }
})
</script>

<style scoped>
.docs-view {
  height: 100%;
  width: 100%;
}
.docs-frame {
  width: 100%;
  height: 100%;
  border: none;
  background: #fff;
}
.docs-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
}
</style>
