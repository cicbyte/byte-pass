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
  const dark = themeStore.resolvedAppearance === "dark";
  doc.documentElement.classList.toggle("dark", dark);
  // 注入的克隆开关：滑块方向由 .dark 驱动自动换向，这里补齐无障碍状态与提示文案
  const sw = doc.querySelector<HTMLButtonElement>("#bp-theme-toggle button[role='switch']");
  if (sw) {
    sw.setAttribute("aria-checked", String(dark));
    sw.title = dark ? "切换到浅色主题" : "切换到深色主题";
  }
}

/** 在文档导航栏注入主题切换开关。VitePress 只在 ≥1280px 才把内建开关摆上
 *  导航栏；文档 iframe 嵌在内容面板里宽度常落在 768–1279px，开关会被折叠
 *  进"更多"菜单——高频操作不该多点一步。外部强改内建开关的 display 会破
 *  坏它的响应式布局，所以改为：隐藏内建开关的两处出现（导航栏 + 菜单里
 *  的重复项），把内建开关**克隆**一份插进导航栏 flex 流——克隆保留 scoped
 *  data-v 属性，外观与原版日/月滑块完全一致，且随 html.dark 自动换向。
 *  点击驱动父应用主题（唯一主题源），watch 再把新主题同步回 iframe */
function installIframeToggle() {
  const doc = frameRef.value?.contentDocument;
  if (!doc) return;

  if (!doc.getElementById("bp-docs-override")) {
    const style = doc.createElement("style");
    style.id = "bp-docs-override";
    style.textContent = [
      // 内建开关两处全隐藏，统一用克隆的开关（避免双开关）
      ".VPNavBarAppearance { display: none !important; }",
      ".VPNavBarExtra .item.appearance { display: none !important; }",
      // 克隆开关的插槽：对齐内建开关的容器布局，前置分隔线与相邻项一致
      ".bp-nav-slot { display: flex; align-items: center; }",
      ".bp-nav-slot::before { content: ''; margin: 0 8px; width: 1px; height: 24px; background: var(--vp-c-divider); }",
    ].join("\n");
    doc.head.appendChild(style);
  }

  const ensureButton = () => {
    if (doc.getElementById("bp-theme-toggle")) return;
    const body = doc.querySelector(".VPNavBar .content-body");
    if (!body) return;
    const slot = doc.createElement("div");
    slot.id = "bp-theme-toggle";
    slot.className = "bp-nav-slot";
    const native = doc.querySelector(".VPNavBarAppearance .VPSwitchAppearance");
    if (native) {
      slot.appendChild(native.cloneNode(true));
    } else {
      // 兜底：VitePress 结构变化找不到内建开关时退化为文字按钮，保证功能可用
      const btn = doc.createElement("button");
      btn.type = "button";
      btn.textContent = "主题";
      btn.style.cssText = "border:none;background:transparent;color:var(--vp-c-text-2);cursor:pointer;";
      slot.appendChild(btn);
    }
    slot.addEventListener("click", () => {
      themeStore.setMode(themeStore.isDark ? "light" : "dark");
    });
    // 插在"更多"（三个点）/ 汉堡按钮之前——各断点下都排进 flex 流，不重叠
    const anchor = body.querySelector(".extra") ?? body.querySelector(".hamburger");
    body.insertBefore(slot, anchor ?? null);
    syncIframeTheme(); // 重插后补齐 aria/title 状态
  };
  ensureButton();

  // VitePress 客户端水合/路由补丁会重建导航栏子树，可能把注入的外来节点
  // 清掉（@load 时插过一次也会消失）。MutationObserver 兜底：发现按钮
  // 缺失立即重插；按钮在位时回调是空操作，开销可忽略
  if (doc.body && doc.body.dataset.bpToggleObserved !== "1") {
    doc.body.dataset.bpToggleObserved = "1";
    const MO = (doc.defaultView ?? window).MutationObserver;
    new MO(ensureButton).observe(doc.body, { childList: true, subtree: true });
  }
}

/** iframe @load：注入开关（先就位），再同步主题与开关状态 */
function syncIframe() {
  installIframeToggle();
  syncIframeTheme();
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
