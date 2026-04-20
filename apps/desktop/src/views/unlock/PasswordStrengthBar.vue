<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{ password: string }>();

const strength = computed(() => {
  const pwd = props.password;
  if (!pwd) return null;
  let score = 0;
  if (pwd.length >= 8) score++;
  if (pwd.length >= 12) score++;
  if (pwd.length >= 16) score++;
  if (/[a-z]/.test(pwd)) score++;
  if (/[A-Z]/.test(pwd)) score++;
  if (/[0-9]/.test(pwd)) score++;
  if (/[^a-zA-Z0-9]/.test(pwd)) score++;
  if (score <= 2) return { text: "弱", cls: "strength-weak", percent: 25 };
  if (score <= 4) return { text: "中", cls: "strength-medium", percent: 50 };
  if (score <= 6) return { text: "强", cls: "strength-strong", percent: 75 };
  return { text: "非常强", cls: "strength-very-strong", percent: 100 };
});
</script>

<template>
  <div v-if="strength" class="strength-bar-wrapper">
    <div class="strength-bar">
      <div class="strength-bar-fill" :class="strength.cls" :style="{ width: strength.percent + '%' }" />
    </div>
    <span :class="['strength-label', strength.cls]">{{ strength.text }}</span>
  </div>
</template>

<style scoped>
.strength-bar-wrapper { display: flex; align-items: center; gap: 10px; margin-top: 8px; }
.strength-bar { flex: 1; height: 4px; background: var(--bg-input); border-radius: 2px; overflow: hidden; }
.strength-bar-fill { height: 100%; border-radius: 2px; transition: width 0.3s ease, background 0.3s ease; }
.strength-bar-fill.strength-weak { background: var(--color-danger); }
.strength-bar-fill.strength-medium { background: var(--color-warning); }
.strength-bar-fill.strength-strong { background: var(--color-success); }
.strength-bar-fill.strength-very-strong { background: var(--color-primary); }
.strength-label { font-size: 12px; font-weight: 500; flex-shrink: 0; }
.strength-label.strength-weak { color: var(--color-danger); }
.strength-label.strength-medium { color: var(--color-warning); }
.strength-label.strength-strong { color: var(--color-success); }
.strength-label.strength-very-strong { color: var(--color-primary); }
</style>
