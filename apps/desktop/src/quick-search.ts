/**
 * 快速搜索窗口入口
 */
import { createApp } from "vue";
import { createPinia } from "pinia";
import Antd from "ant-design-vue";
import "ant-design-vue/dist/reset.css";
import "@/themes/derivation.css";
import "@/styles/global.css";
import App from "./views/quick-search/index.vue";
import { useThemeStore } from "@/stores/theme";

const app = createApp(App);
app.use(createPinia());
app.use(Antd);
// 主题初始化
useThemeStore().initialize();
app.mount("#app");
