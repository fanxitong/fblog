import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath } from 'node:url';
import AutoImport from 'unplugin-auto-import/vite';
import Components from 'unplugin-vue-components/vite';
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
  // 前端源码统一放在 webui/，构建产物交给 Loco 静态中间件托管。
  root: 'webui',
  build: {
    outDir: '../public/build',
    emptyOutDir: true,
  },
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./webui', import.meta.url)),
    },
  },
  server: {
    host: 'localhost',
    port: 5173,
    proxy: {
      // 开发期把 API 请求转发给本机 Loco 服务。
      '/api': 'http://localhost:5150',
    },
  },
  // 只检查前端源码：构建产物、Rust 代码与配置由各自工具负责。
  lint: {
    ignorePatterns: [
      'public/**',
      'storage/**',
      'target/**',
      'node_modules/**',
      'contents/**',
      'docs/**',
      'builder/**',
      'webui/src/types/**',
      '**/*.rs',
      '**/*.toml',
      '**/*.yaml',
      '**/*.yml',
      '**/*.md',
    ],
  },
  fmt: {
    printWidth: 120,
    tabWidth: 2,
    singleQuote: true,
    ignorePatterns: [
      'public/**',
      'storage/**',
      'target/**',
      'node_modules/**',
      'contents/**',
      'docs/**',
      'builder/**',
      'webui/src/types/**',
      '**/*.rs',
      '**/*.toml',
      '**/*.yaml',
      '**/*.yml',
      '**/*.md',
    ],
  },
  plugins: lazyPlugins(() => [
    vue(),
    // Element Plus 按需引入，避免打包整个组件库。
    AutoImport({
      resolvers: [ElementPlusResolver()],
      dts: 'src/types/auto-imports.d.ts',
    }),
    Components({
      resolvers: [ElementPlusResolver()],
      dts: 'src/types/components.d.ts',
    }),
    tailwindcss(),
  ]),
});
