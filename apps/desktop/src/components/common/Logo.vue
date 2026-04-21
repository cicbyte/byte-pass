<script setup lang="ts">
/**
 * byte-pass Logo（盾牌 + 锁孔 · 透明背景 · 动态着色）
 *
 * 着色：SVG 用 fill="currentColor"，颜色由 CSS color 控制。
 */
withDefaults(defineProps<{
  size?: number;
  color?: string;
}>(), {
  size: 26,
  color: "currentColor",
});
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 128 128"
    :style="{ color }"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-label="byte-pass"
    role="img"
  >
    <!-- 盾牌填充（半透明） -->
    <path
      d="M64 12L18 32v32c0 24 20 42 46 52 26-10 46-28 46-52V32L64 12z"
      fill="currentColor"
      opacity="0.12"
    />
    <!-- 盾牌描边 -->
    <path
      d="M64 12L18 32v32c0 24 20 42 46 52 26-10 46-28 46-52V32L64 12z"
      stroke="currentColor"
      stroke-width="5"
      fill="none"
    />
    <!-- 锁孔圆环 -->
    <circle cx="64" cy="54" r="14" fill="none" stroke="currentColor" stroke-width="5" />
    <!-- 锁孔竖条 -->
    <rect x="60" y="64" width="8" height="20" rx="4" fill="currentColor" />
  </svg>
</template>
