<script setup lang="ts">
/**
 * 右键上下文菜单组件
 *
 * 用法：在父组件监听 @contextmenu，调用 show(event, items)
 */
import { ref, onMounted, onBeforeUnmount } from "vue";

export interface ContextMenuItem {
  key: string;
  label: string;
  icon?: any;
  danger?: boolean;
  divider?: boolean;
  disabled?: boolean;
}

const visible = ref(false);
const x = ref(0);
const y = ref(0);
const items = ref<ContextMenuItem[]>([]);
let resolveAction: ((key: string | null) => void) | null = null;

function show(event: MouseEvent, menuItems: ContextMenuItem[]): Promise<string | null> {
  event.preventDefault();
  event.stopPropagation();

  items.value = menuItems;
  x.value = event.clientX;
  y.value = event.clientY;

  // 边界修正
  const menuWidth = 180;
  const menuHeight = menuItems.length * 36;
  if (x.value + menuWidth > window.innerWidth) x.value = window.innerWidth - menuWidth - 8;
  if (y.value + menuHeight > window.innerHeight) y.value = window.innerHeight - menuHeight - 8;

  visible.value = true;

  return new Promise((resolve) => {
    resolveAction = resolve;
  });
}

function handleClick(key: string) {
  visible.value = false;
  resolveAction?.(key);
  resolveAction = null;
}

function handleClickOutside() {
  visible.value = false;
  resolveAction?.(null);
  resolveAction = null;
}

onMounted(() => {
  document.addEventListener("click", handleClickOutside);
  document.addEventListener("contextmenu", handleClickOutside);
});

onBeforeUnmount(() => {
  document.removeEventListener("click", handleClickOutside);
  document.removeEventListener("contextmenu", handleClickOutside);
});

defineExpose({ show });
</script>

<template>
  <Teleport to="body">
    <Transition name="ctx">
      <div
        v-if="visible"
        class="ctx-menu"
        :style="{ left: x + 'px', top: y + 'px' }"
        @click.stop
      >
        <template v-for="item in items" :key="item.key">
          <div v-if="item.divider" class="ctx-divider" />
          <div
            v-else
            class="ctx-item"
            :class="{ danger: item.danger, disabled: item.disabled }"
            @click="!item.disabled && handleClick(item.key)"
          >
            <component :is="item.icon" v-if="item.icon" class="ctx-icon" />
            <span>{{ item.label }}</span>
          </div>
        </template>
      </div>
    </Transition>
  </Teleport>
</template>

<style>
.ctx-menu {
  position: fixed;
  z-index: 9999;
  min-width: 160px;
  padding: 4px;
  background: var(--bg-elevated);
  border: 1px solid var(--border-base);
  border-radius: 8px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
}

.ctx-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  font-size: 13px;
  color: var(--text-primary);
  border-radius: 5px;
  cursor: pointer;
  transition: background 100ms ease;
}
.ctx-item:hover {
  background: var(--color-primary-bg);
}
.ctx-item.danger:hover {
  background: var(--danger-bg);
  color: var(--color-danger);
}
.ctx-item.disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.ctx-icon {
  font-size: 14px;
  color: var(--text-tertiary);
  flex-shrink: 0;
}
.ctx-item:hover .ctx-icon {
  color: inherit;
}

.ctx-divider {
  height: 1px;
  background: var(--border-light);
  margin: 4px 8px;
}

.ctx-enter-active { transition: opacity 100ms ease, transform 100ms ease; }
.ctx-leave-active { transition: opacity 80ms ease; }
.ctx-enter-from, .ctx-leave-to { opacity: 0; transform: scale(0.95); }
</style>
