#!/usr/bin/env node
import { runSteps, wantsHelp } from '../lib/run-steps.js';

const args = process.argv.slice(2);

if (wantsHelp(args)) {
  console.log('用法：vp run deploy:ubuntu [--skip-pull] [--skip-export]');
  console.log('拉取镜像、在挂载生产库的容器中执行迁移与预渲染，然后启动服务。');
} else {
  const steps = [];

  if (!args.includes('--skip-pull')) {
    steps.push(['docker', 'compose', 'pull']);
  }

  // 一次性任务容器与正式服务共享命名卷和 bind mount，因此能看到同一份数据。
  steps.push(
    ['docker', 'compose', 'run', '--rm', 'fblog', './fblog-cli', 'db', 'migrate'],
    ['docker', 'compose', 'run', '--rm', 'fblog', './fblog-cli', 'task', 'prerender'],
  );

  if (!args.includes('--skip-export')) {
    steps.push(['docker', 'compose', 'run', '--rm', 'fblog', './fblog-cli', 'task', 'export']);
  }

  steps.push(['docker', 'compose', 'up', '-d'], ['docker', 'compose', 'ps']);
  runSteps(steps);
}
