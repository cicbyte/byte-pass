import { defineConfig } from 'vitepress'

// byte-pass 文档站配置
// base 设为 /docs/：构建产物部署到桌面端 public/docs/，经 Tauri webview 同源 iframe 加载
export default defineConfig({
  title: 'byte-pass',
  description: '本地优先的密码管理器 · 零知识 · 端到端加密',
  base: '/docs/',
  lang: 'zh-CN',
  lastUpdated: true,
  themeConfig: {
    nav: [
      { text: '指南', link: '/guide' },
      { text: 'CLI', link: '/cli' },
      { text: '同步', link: '/sync' },
    ],
    sidebar: [
      {
        text: '开始',
        items: [
          { text: '简介', link: '/' },
          { text: '快速开始', link: '/guide' },
        ],
      },
      {
        text: '参考',
        items: [
          { text: 'CLI 命令', link: '/cli' },
          { text: '局域网同步', link: '/sync' },
        ],
      },
    ],
    outline: { label: '本页目录' },
    docFooter: { prev: '上一页', next: '下一页' },
    darkModeSwitchLabel: '主题',
    darkModeSwitchTitle: '切换到深色主题',
    lightModeSwitchTitle: '切换到浅色主题',
    sidebarMenuLabel: '菜单',
    returnToTopLabel: '回到顶部',
    langMenuLabel: '语言',
  },
})
