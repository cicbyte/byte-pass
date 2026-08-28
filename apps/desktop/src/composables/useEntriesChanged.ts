/**
 * 监听数据变更事件（entries:changed）自动重拉
 *
 * 后端 auto_save 成功后广播；用于跨窗口/跨页面保持列表新鲜
 * （如 quick-add 落库后主窗口立即刷新）。幂等：同窗口自身操作
 * 触发的重拉无害。
 */
import { onMounted, onUnmounted } from "vue";
import { listen } from "@tauri-apps/api/event";

export function useEntriesChanged(callback: () => void) {
  let unlisten: Promise<() => void> | null = null;
  onMounted(() => {
    unlisten = listen("entries:changed", () => callback());
  });
  onUnmounted(() => {
    unlisten?.then((fn) => fn());
  });
}
