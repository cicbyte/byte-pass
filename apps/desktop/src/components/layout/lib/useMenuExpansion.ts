import { ref } from "vue";

/**
 * 侧边栏分组展开状态
 *
 * 用 Set 记录当前展开的分组 key。Vue 不追踪 Set 的原地 mutation（add/delete），
 * 故 toggle 时重建整个 Set 以触发响应式更新；消费方 SidebarNav 通过 props.expanded.has(key)
 * 判定展开态，传入的是 ref 解包后的 Set。
 */
export function useMenuExpansion() {
  const expanded = ref<Set<string>>(new Set());

  function toggleGroup(key: string) {
    const next = new Set(expanded.value);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    expanded.value = next;
  }

  return { expanded, toggleGroup };
}
