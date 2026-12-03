#!/usr/bin/env node
import { runSteps, wantsHelp } from '../lib/run-steps.js';

if (wantsHelp()) {
  console.log('用法：vp run docker:check');
  console.log('构建 CI 镜像，并用 .env.example 校验 Compose 配置。');
} else {
  // 本地校验不应依赖服务器的 /etc/fblog.env，固定使用模板环境文件。
  process.env.FBLOG_ENV_FILE = '.env.example';
  runSteps([
    ['docker', 'build', '-t', 'fblog:ci', '.'],
    ['docker', 'compose', 'config'],
  ]);
}
