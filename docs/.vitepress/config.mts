import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'tavernkit',
  description: 'Git-native layered worldbook compiler and asset governance toolkit',
  base: '/tavernkit/',
  appearance: 'dark',
  cleanUrls: true,
  ignoreDeadLinks: false,
  srcExclude: ['README.md'],
  themeConfig: {
    search: {
      provider: 'local',
    },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/jiozhaoyue/tavernkit' },
    ],
  },
  locales: {
    en: {
      label: 'English',
      lang: 'en-US',
      link: '/en/',
      themeConfig: {
        nav: [
          { text: 'Architecture', link: '/en/architecture/overview' },
          { text: 'Guides', link: '/en/guides/cli-reference' },
          { text: '中文', link: '/zh/' },
        ],
        sidebar: [
          {
            text: 'Start',
            items: [{ text: 'Overview', link: '/en/' }],
          },
          {
            text: 'Architecture',
            items: [
              { text: 'Crate DAG & Core Boundary', link: '/en/architecture/overview' },
              { text: 'Branch & Timeline DAG', link: '/en/architecture/branch-dag' },
              { text: 'Branch Contract & Operators', link: '/en/architecture/branch-contract' },
              { text: 'Workspace Project Model', link: '/en/architecture/workspace-model' },
              { text: 'Four-Layer Relation Graph', link: '/en/architecture/relation-graph' },
              { text: 'Two-Class Media Layering', link: '/en/architecture/media-layers' },
              { text: 'Atomic Property Cards', link: '/en/architecture/property-cards' },
              { text: 'Constant-Size Axioms', link: '/en/architecture/composition-axioms' },
            ],
          },
          {
            text: 'Guides',
            items: [
              { text: 'Fine-Grained Locking', link: '/en/guides/locking' },
              { text: 'Media Note Triage', link: '/en/guides/media-triage' },
              { text: 'Multi-Root Editor Workspaces', link: '/en/guides/multi-root-editor' },
              { text: 'REST API Security', link: '/en/guides/rest-api-security' },
              { text: 'CLI Reference', link: '/en/guides/cli-reference' },
              { text: 'Public Repository Hygiene', link: '/en/guides/public-sanitization' },
            ],
          },
        ],
      },
    },
    zh: {
      label: '简体中文',
      lang: 'zh-CN',
      link: '/zh/',
      themeConfig: {
        nav: [
          { text: '架构', link: '/zh/architecture/overview' },
          { text: '指南', link: '/zh/guides/cli-reference' },
          { text: 'English', link: '/en/' },
        ],
        sidebar: [
          {
            text: '开始',
            items: [{ text: '概览', link: '/zh/' }],
          },
          {
            text: '架构',
            items: [
              { text: 'Crate 依赖与纯净边界', link: '/zh/architecture/overview' },
              { text: '分支与线性时间轴 DAG', link: '/zh/architecture/branch-dag' },
              { text: '分支契约与合并算子', link: '/zh/architecture/branch-contract' },
              { text: '工作区逻辑项目模型', link: '/zh/architecture/workspace-model' },
              { text: '四层下钻关系图谱', link: '/zh/architecture/relation-graph' },
              { text: '两类媒介与正史叠层', link: '/zh/architecture/media-layers' },
              { text: '原子属性卡', link: '/zh/architecture/property-cards' },
              { text: '常数级通用公理', link: '/zh/architecture/composition-axioms' },
            ],
          },
          {
            text: '指南',
            items: [
              { text: '细颗粒度锁定与解锁', link: '/zh/guides/locking' },
              { text: '媒介笔记分拣', link: '/zh/guides/media-triage' },
              { text: '多根编辑器工作区', link: '/zh/guides/multi-root-editor' },
              { text: 'REST API 安全边界', link: '/zh/guides/rest-api-security' },
              { text: 'CLI 命令速查', link: '/zh/guides/cli-reference' },
              { text: '公开仓脱敏规范', link: '/zh/guides/public-sanitization' },
            ],
          },
        ],
      },
    },
  },
})
