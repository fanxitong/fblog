#!/usr/bin/env node
import { runSteps, wantsHelp } from '../lib/run-steps.js';

const args = process.argv.slice(2);

if (wantsHelp(args)) {
  console.log('用法：vp run docker:build [--tag 镜像名]');
  console.log('默认镜像名由 FBLOG_IMAGE 指定，未设置时为 fblog:local。');
} else {
  let tag = process.env.FBLOG_IMAGE || 'fblog:local';
  const tagIndex = args.indexOf('--tag');
  const tagValue = tagIndex >= 0 ? args[tagIndex + 1] : undefined;

  if (tagIndex >= 0 && (!tagValue || tagValue.startsWith('--'))) {
    console.error('参数错误：--tag 后必须指定镜像名。');
    process.exitCode = 1;
  } else {
    if (tagIndex >= 0) {
      tag = tagValue;
      args.splice(tagIndex, 2);
    }
    runSteps([['docker', 'build', '-t', tag, '.']]);
  }
}
