#!/usr/bin/env node
import { runSteps, wantsHelp } from './lib/run-steps.js';

if (wantsHelp()) {
  console.log('用法：vp run build:release');
  console.log('按顺序构建前端静态资源、预渲染文章页、导出 Markdown 与 Rust 二进制。');
} else {
  // vp run 调用 package.json 中的薄脚本，避免在这里重复 Cargo 命令。
  runSteps([
    ['vp', 'build'],
    ['vp', 'run', 'prerender'],
    ['vp', 'run', 'export'],
    ['vp', 'run', 'build:rust'],
  ]);
}
