import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/// 项目根目录：所有步骤都从仓库根执行，避免调用位置影响相对路径。
export const projectRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

/// 判断入口脚本是否只请求帮助。
export function wantsHelp(args = process.argv.slice(2)) {
  return args.includes('--help') || args.includes('-h');
}

// 未在 PATH 中找到 vp 时回退到本地安装的项目 CLI。
function invoke(command, args, cwd) {
  const options = { cwd, stdio: 'inherit', shell: false };
  const result = spawnSync(command, args, options);
  if (command !== 'vp' || result.error?.code !== 'ENOENT') {
    return result;
  }

  // 本地 vp 是 ESM 脚本，用当前 Node 直接运行，避开 Windows 下 .cmd 的兼容问题。
  const localVp = path.join(projectRoot, 'node_modules', 'vite-plus', 'bin', 'vp');
  return spawnSync(process.execPath, [localVp, ...args], options);
}

/// 按给定顺序执行命令；任一步失败立即返回 false。
export function runSteps(steps, { cwd = projectRoot } = {}) {
  for (const step of steps) {
    const [command, ...args] = Array.isArray(step) ? step : [step];
    console.log(`▶ ${[command, ...args].join(' ')}`);
    const result = invoke(command, args, cwd);
    if (result.error) {
      console.error(`命令执行失败：${command}（${result.error.message}）`);
      process.exitCode = result.status ?? 1;
      return false;
    }
    if (result.status !== 0) {
      console.error(`命令返回非零状态：${[command, ...args].join(' ')}`);
      process.exitCode = result.status ?? 1;
      return false;
    }
  }
  return true;
}
