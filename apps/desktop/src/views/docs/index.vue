<template>
  <div class="docs-view">
    <iframe
      v-if="ready"
      ref="frameRef"
      :src="frameSrc"
      class="docs-frame"
      title="byte-pass 文档"
      @load="syncIframe"
    />
    <div v-else class="docs-empty">
      <EmptyState
        :icon="hint === '文档加载中…' ? LoadingOutlined : FileTextOutlined"
        :title="hint"
        description="文档站构建产物缺失时，运行 pnpm docs:build 后重新进入本页面"
        variant="panel"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from "vue";
import { LoadingOutlined, FileTextOutlined } from "@ant-design/icons-vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { useThemeStore } from "@/stores/theme";

// VitePress 构建产物部署在 public/docs/（pnpm docs:build 拷到 dist/docs/），同源加载。
// base 配置为 /docs/，iframe 指向 /docs/index.html 即加载文档首页。
const ready = ref(false);
const frameSrc = ref("about:blank");
const hint = ref("文档加载中…");
const frameRef = ref<HTMLIFrameElement>();

const themeStore = useThemeStore();

/** 同步主题到 iframe（同源，直接操作 contentDocument）
 *  VitePress 的暗色样式由 <html> 上的 .dark class 驱动 */
function syncIframeTheme() {
  const doc = frameRef.value?.contentDocument;
  if (!doc) return;
  const html = doc.documentElement;
  if (themeStore.resolvedAppearance === "dark") {
    html.classList.add("dark");
  } else {
    html.classList.remove("dark");
  }
}

/** 隐藏 VitePress 自带的主题切换按钮（藏在"更多"菜单里且与父应用冲突——
 *  主题源头是父应用的导航栏切换，iframe 跟随即可） */
function hideIframeToggle() {
  const doc = frameRef.value?.contentDocument;
  if (!doc || doc.getElementById("bp-docs-override")) return;
  const style = doc.createElement("style");
  style.id = "bp-docs-override";
  style.textContent = ".VPNavBarAppearance { display: none !important; }";
  doc.head.appendChild(style);
}

/** iframe @load：首次载入后同步主题 + 隐藏内部切换 */
function syncIframe() {
  syncIframeTheme();
  hideIframeToggle();
}

// 父应用切换明暗时，实时同步给 iframe（不重载）
watch(
  () => themeStore.resolvedAppearance,
  () => syncIframeTheme()
);

onMounted(async () => {
  // 探测 /docs/index.html 是否为 VitePress 产物。dev 模式下产物缺失时
  // vite 会 SPA fallback 返回应用自身的 index.html（res.ok 恒 true），
  // 若只判状态码会把应用塞进 iframe 造成无限套娃——必须校验内容。
  try {
    const res = await fetch("/docs/index.html");
    const text = res.ok ? await res.text() : "";
    if (text.includes("VITEPRESS") || text.includes("vitepress")) {
      frameSrc.value = "/docs/index.html";
      ready.value = true;
    } else {
      hint.value = "文档未构建：请在 apps/desktop 下运行 pnpm docs:build";
    }
  } catch {
    hint.value = "文档加载失败：请先运行 pnpm docs:build";
  }
});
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
  /* 加载中/空白期的底色走主题（暗色下不刺眼），iframe 载入后即被覆盖 */
  background: var(--bg-elevated);
}
.docs-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
}
</style>
