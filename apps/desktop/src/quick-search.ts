/**
 * 快速搜索窗口入口
 */
import { createApp } from "vue";
import Antd from "ant-design-vue";
import "ant-design-vue/dist/reset.css";
import App from "./views/quick-search/index.vue";

const app = createApp(App);
app.use(Antd);
app.mount("#app");
