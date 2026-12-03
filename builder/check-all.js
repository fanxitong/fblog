#!/usr/bin/env node
import { runSteps, wantsHelp } from './lib/run-steps.js';

if (wantsHelp()) {
  console.log('用法：vp run check:all');
  console.log('依次执行 Rust 格式、Clippy、测试、前端检查、类型检查与文档构建。');
} else {
  // 后端与文档检查统一走 package.json 薄脚本，前端内建命令直接调用 vp。
  runSteps([
    ['vp', 'run', 'fmt:check'],
    ['vp', 'run', 'clippy'],
    ['vp', 'run', 'test:rust'],
    ['vp', 'check'],
    ['vp', 'run', 'types:check'],
    ['vp', 'run', 'check:docs'],
  ]);
}
