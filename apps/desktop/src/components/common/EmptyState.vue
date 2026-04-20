<script setup lang="ts">
import { onMounted, ref } from "vue";
import gsap from "gsap";
import { motionDisabled } from "@/composables/useMotion";

/**
 * 统一空状态组件（全局复用）
 *
 * 两种变体：
 * - page：页面级大空状态，带装饰性图标容器、标题、描述、可选操作按钮
 * - panel：面板级小空状态，紧凑内嵌
 *
 * Props:
 * - icon: ant-design 图标组件
 * - title: 主标题
 * - description: 描述文字
 * - variant: 'page' | 'panel'
 * - size: 'default' | 'small'（仅 panel 模式生效）
 * - inline: true 时跟随父容器流式布局（仅 panel 模式生效）
 *
 * Slots:
 * - action: 操作按钮区域
 */
withDefaults(
  defineProps<{
    icon?: any;
    title: string;
    description?: string;
    variant?: "page" | "panel";
    size?: "default" | "small";
    inline?: boolean;
  }>(),
  {
    icon: null,
    description: "",
    variant: "page",
    size: "default",
    inline: false,
  }
);

const rootRef = ref<HTMLElement>();

onMounted(() => {
  const el = rootRef.value;
  if (!el || motionDisabled()) return;

  // 图标容器弹入
  const iconWrap = el.querySelector<HTMLElement>(".es-icon-wrap");
  if (iconWrap) {
    gsap.fromTo(
      iconWrap,
      { scale: 0.6, autoAlpha: 0 },
      { scale: 1, autoAlpha: 1, duration: 0.5, ease: "back.out(1.4)" }
    );
  }
  // 文字错峰淡入
  const texts = el.querySelectorAll<HTMLElement>(
    ".es-title, .es-desc, .es-action"
  );
  if (texts.length) {
    gsap.fromTo(
      texts,
      { y: 12, autoAlpha: 0 },
      {
        y: 0,
        autoAlpha: 1,
        stagger: 0.08,
        delay: 0.15,
        duration: 0.4,
        ease: "power2.out",
      }
    );
  }

  // 装饰圆点浮动动画
  const dots = el.querySelectorAll<HTMLElement>(".es-dot");
  dots.forEach((dot, i) => {
    gsap.to(dot, {
      y: -6 + Math.random() * 12,
      x: -4 + Math.random() * 8,
      duration: 2.5 + i * 0.5,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut",
    });
  });
});
</script>

<template>
  <!-- Page 级空状态 -->
  <div
    v-if="variant === 'page'"
    ref="rootRef"
    class="es-page"
  >
    <div class="es-icon-wrap">
      <!-- 装饰圆点 -->
      <span class="es-dot dot-1" />
      <span class="es-dot dot-2" />
      <span class="es-dot dot-3" />
      <component :is="icon" v-if="icon" class="es-icon" />
      <div v-else class="es-icon-placeholder">
        <svg viewBox="0 0 48 48" fill="none">
          <rect x="8" y="6" width="32" height="36" rx="4" stroke="currentColor" stroke-width="2" />
          <line x1="16" y1="16" x2="32" y2="16" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
          <line x1="16" y1="24" x2="28" y2="24" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
          <line x1="16" y1="32" x2="24" y2="32" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        </svg>
      </div>
    </div>
    <div class="es-title">{{ title }}</div>
    <div v-if="description" class="es-desc">{{ description }}</div>
    <div v-if="$slots.action" class="es-action">
      <slot name="action" />
    </div>
  </div>

  <!-- Panel 级空状态（保持原有紧凑风格） -->
  <div
    v-else
    ref="rootRef"
    class="es-panel"
    :class="[size, { inline, absolute: !inline }]"
  >
    <component :is="icon" v-if="icon" class="es-panel-icon" />
    <div class="es-panel-text">{{ title }}</div>
    <div v-if="description" class="es-panel-hint">{{ description }}</div>
  </div>
</template>

<style scoped>
/* ============ Page 级空状态 ============ */
.es-page {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 60px 24px;
  text-align: center;
  grid-column: 1 / -1;
}

/* 图标容器 */
.es-icon-wrap {
  position: relative;
  width: 96px;
  height: 96px;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: 24px;
  border-radius: 28px;
  background: linear-gradient(
    135deg,
    var(--color-primary-bg) 0%,
    var(--bg-elevated) 100%
  );
  border: 1px solid var(--border-light);
  box-shadow: 0 8px 32px -8px rgba(0, 0, 0, 0.08);
}

.es-icon {
  font-size: 40px;
  color: var(--color-primary);
  opacity: 0.85;
}

.es-icon-placeholder {
  width: 40px;
  height: 40px;
  color: var(--color-primary);
  opacity: 0.6;
}

.es-icon-placeholder svg {
  width: 100%;
  height: 100%;
}

/* 装饰浮动圆点 */
.es-dot {
  position: absolute;
  border-radius: 50%;
  pointer-events: none;
  opacity: 0.5;
}

.dot-1 {
  width: 8px;
  height: 8px;
  background: var(--color-primary);
  top: -4px;
  right: -4px;
  opacity: 0.35;
}

.dot-2 {
  width: 6px;
  height: 6px;
  background: var(--color-primary);
  bottom: 8px;
  left: -8px;
  opacity: 0.2;
}

.dot-3 {
  width: 5px;
  height: 5px;
  background: var(--color-primary);
  top: 16px;
  left: -12px;
  opacity: 0.25;
}

/* 文字 */
.es-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: 8px;
  letter-spacing: -0.01em;
}

.es-desc {
  font-size: 13px;
  color: var(--text-tertiary);
  line-height: 1.6;
  max-width: 320px;
  margin-bottom: 20px;
}

.es-action {
  display: flex;
  gap: 8px;
  align-items: center;
}

/* ============ Panel 级空状态 ============ */
.es-panel {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  text-align: center;
}

.es-panel.absolute {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.es-panel.default .es-panel-icon {
  font-size: 28px;
  color: var(--text-disabled);
}
.es-panel.default .es-panel-text {
  font-size: 12px;
  color: var(--text-disabled);
}
.es-panel.default .es-panel-hint {
  font-size: 11px;
  color: var(--text-disabled);
  opacity: 0.85;
}

.es-panel.small {
  gap: 6px;
}
.es-panel.small .es-panel-icon {
  font-size: 20px;
  color: var(--text-disabled);
}
.es-panel.small .es-panel-text {
  font-size: 12px;
  color: var(--text-disabled);
}
.es-panel.small .es-panel-hint {
  font-size: 11px;
  color: var(--text-disabled);
  opacity: 0.85;
}
</style>
