/**
 * 快速添加窗口入口
 */
import { createApp } from "vue";
import Antd from "ant-design-vue";
import "ant-design-vue/dist/reset.css";
import App from "./views/quick-add/index.vue";

const app = createApp(App);
app.use(Antd);
app.mount("#app");
