import { spawn } from 'node:child_process';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

function normalizeWindowsPath(directoryPath) {
  if (process.platform !== 'win32') {
    return directoryPath;
  }

  return directoryPath.replace(/^([a-z]):/, (_match, driveLetter) => `${driveLetter.toUpperCase()}:`);
}

const scriptDirectory = path.dirname(fileURLToPath(import.meta.url));
const projectRoot = normalizeWindowsPath(path.resolve(scriptDirectory, '..'));
const vitestExecutable = path.join(projectRoot, 'node_modules', 'vitest', 'vitest.mjs');
const vitestArguments = process.argv.slice(2);

// FORK-MODIFICATION 2026-12-02：给 worker 数量设上限。
//
// 修的症状：全量跑时偶发 "Error: Worker exited unexpectedly"，少报一个测试文件，
// 且没有任何断言失败。那是 worker 进程被拖死了，不是用例挂了。
// 出现在「单测与 Rust release 编译并行」时（cargo 占用 >1GB，套件又按核数开满 worker）。
//
// 设上限后，套件的峰值内存可预期；上限足够高，普通机器上不会变慢，
// 也可以在命令行用 --maxWorkers / --maxWorkers=<n> 显式覆盖。
const cpuCount = os.cpus().length;

// FORK-MODIFICATION 2026-12-11：把「会拉起 Windows PowerShell」的重用例拆成单独一趟，串行跑。
//
// 修的症状（2026-12-11 实测）：全量 `npm run check` 里
// `src-tauri/installer/__tests__/` 下的三个文件集体假红 —— 8 条用例红，症状统一是
// `spawnSync` 的 `status === null`（子进程被它自己的 `timeout` 杀掉），或
// 版本读取返回空串（同样是那个子进程没跑完）。同一个文件单独跑是绿的
// （install-log 定向复测 10/10，Duration 364.72s）⇒ 不是用例逻辑坏了。
//
// 根因是**资源争抢**，不是产品代码：这三个文件每次都要拉起 Windows PowerShell 5.1
// （本机满载时冷启实测 8~15 秒；单实例守卫还要做全机进程枚举 = WMI），
// 却和另外 384 个文件共用同一批 worker。机器被外部进程打满时
// （2026-12-11 实测 CPU 100%、火绒 HIPS / ToDesk / 钉钉 / AlibabaProtect 在抢核），
// PowerShell 排不上 CPU，60s / 120s / 300s 的 spawnSync 预算全部被打穿
// ⇒ 门禁红，而脚本其实全部通过。
//
// 修法：分两趟。轻的一趟照旧并发；重的一趟 `--maxWorkers=1` 串行，
// PowerShell 不再和全套件抢 CPU，预算回到「够用」而不是「靠运气」。
//
// 只在「全量跑」（`run` 且没有指定文件）时拆；指定文件跑与 watch 模式行为不变。
const HEAVY_PS_TEST_FILES = [
  'src-tauri/installer/__tests__/early-guard.test.ts',
  'src-tauri/installer/__tests__/install-log.test.ts',
  'src-tauri/installer/__tests__/single-instance-guard.test.ts',
];

/**
 * 采样当前**全机** CPU 占用率（0..1）。
 *
 * os.cpus() 的 times 是系统级累计秒数，所以主线程忙等照样能读到别的进程占了多少核。
 * 采样窗口取 250 ms：太短会被瞬时抖动带偏，太长会让每次开跑都多等半秒。
 */
function sampleCpuUtilization() {
  const before = os.cpus().map(cpu => ({ ...cpu.times }));
  const startedAt = process.hrtime.bigint();

  while (process.hrtime.bigint() - startedAt < 250_000_000n) {
    // 忙等采样窗口
  }

  const after = os.cpus().map(cpu => ({ ...cpu.times }));
  const elapsedSeconds = Number(process.hrtime.bigint() - startedAt) / 1e9;
  let busySeconds = 0;

  for (const [index, start] of before.entries()) {
    const end = after[index];

    busySeconds += (end.user - start.user) + (end.nice - start.nice)
      + (end.sys - start.sys) + (end.irq - start.irq);
  }

  if (elapsedSeconds <= 0 || before.length === 0) {
    return 0;
  }

  return Math.min(1, Math.max(0, busySeconds / (elapsedSeconds * before.length)));
}

/**
 * 按「当前还剩多少并行度」决定 worker 数。
 *
 * 2026-12-11 实测：机器被外部进程（火绒 HIPS / ToDesk / 钉钉 / AlibabaProtect）打满时，
 * 按核数开满 8 个 worker 会让 worker 自己被拖死 —— vitest 报
 * "Worker exited unexpectedly"、少报测试文件、**零断言失败**，门禁因此假红。
 * 那是资源问题，不是用例问题。
 *
 * 所以 worker 数不再只按核数定，还要看当下还剩多少核可用：
 * 满载时自动收敛到 2 个，空闲时仍用满 8 个（不拖慢健康机器）。
 */
function computeMaxWorkers() {
  const utilization = sampleCpuUtilization();
  const availableParallelism = Math.max(1, cpuCount * (1 - utilization));

  return {
    workers: Math.max(2, Math.min(cpuCount - 1, 8, Math.floor(availableParallelism))),
    utilization,
  };
}

/**
 * 追加 --maxWorkers（除非命令行已经显式给了）。
 */
function withMaxWorkers(args, workers) {
  if (args.some(argument => argument.startsWith('--maxWorkers'))) {
    return args;
  }

  return [...args, `--maxWorkers=${workers}`];
}

/**
 * 跑一趟 vitest：输出照常流到控制台，同时把文本留一份用于判别失败性质。
 */
async function runVitest(args, label, workers) {
  const finalArgs = withMaxWorkers(args, workers);

  console.log(`[vitest] ${label} cpus=${cpuCount} maxWorkers=${workers}`);

  const child = spawn(process.execPath, [vitestExecutable, ...finalArgs], {
    cwd: projectRoot,
    env: process.env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const chunks = [];

  child.stdout.on('data', (chunk) => {
    chunks.push(chunk);
    process.stdout.write(chunk);
  });
  child.stderr.on('data', (chunk) => {
    chunks.push(chunk);
    process.stderr.write(chunk);
  });

  const code = await new Promise((resolve) => {
    child.on('close', resolve);
  });

  return { code: code ?? 1, output: Buffer.concat(chunks).toString('utf8') };
}

/**
 * 判别「这一趟为什么红」。
 *
 * failedFiles：摘要行里**真的挂了用例**的测试文件数。
 * crashed：worker 进程被拖死（"Worker exited unexpectedly"）。
 *
 * 两者必须分开看：只有「零用例失败 + worker 被拖死」才是资源问题（可重跑）；
 * 一旦有用例真的挂了，重跑只会把同一个失败再跑一遍，掩盖现场。
 */
function summarizeFailure(output) {
  const summaryLine = output.match(/Test Files\s+([^\n]*)/);
  const failedFiles = summaryLine
    ? Number((summaryLine[1].match(/(\d+)\s+failed/) ?? [])[1] ?? 0)
    : 0;
  const crashed = /Worker exited unexpectedly/i.test(output)
    || /worker forks emitted error/i.test(output)
    || /Workers terminated unexpectedly/i.test(output);

  return { failedFiles, crashed };
}

/**
 * 跑一趟；红了就按「是不是资源问题」决定要不要降并发重跑。
 *
 * workerPlan 是这一趟的尝试序列（每次的 worker 数）。资源问题就降并发再试；
 * 真的有断言失败则立刻停 —— 门禁必须如实红。
 */
async function runPass(args, label, workerPlan) {
  let lastCode = 1;

  for (const [index, workers] of workerPlan.entries()) {
    const attempt = await runVitest(
      args,
      index === 0 ? label : `${label}（第 ${index + 1} 次尝试，降并发重跑）`,
      workers,
    );

    lastCode = attempt.code;

    if (lastCode === 0) {
      return 0;
    }

    const { failedFiles, crashed } = summarizeFailure(attempt.output);

    if (!crashed || failedFiles > 0) {
      return lastCode;
    }

    console.log(
      `[vitest] ${label} 因 worker 被拖死而红（failedFiles=${failedFiles}，零断言失败）`
      + ' ⇒ 判定为资源问题，降并发重跑',
    );
  }

  return lastCode;
}

// 只看「run」后面的位置参数：`run` 本身是子命令，不是文件筛选条件。
const positionalArguments = vitestArguments.slice(1).filter(argument => !argument.startsWith('-'));
const isFullSuiteRun = vitestArguments[0] === 'run' && positionalArguments.length === 0;

if (isFullSuiteRun) {
  const lightArguments = [
    ...vitestArguments,
    ...HEAVY_PS_TEST_FILES.map(file => `--exclude=${file}`),
  ];
  const { workers: lightWorkers } = computeMaxWorkers();
  const lightExit = await runPass(
    lightArguments,
    '轻量批次（并发）',
    [lightWorkers, Math.max(2, Math.floor(lightWorkers / 2)), 2],
  );

  if (lightExit !== 0) {
    process.exit(lightExit);
  }

  const heavyArguments = [...vitestArguments, ...HEAVY_PS_TEST_FILES];
  process.exit(await runPass(heavyArguments, 'PowerShell 重批次（串行）', [1, 1]));
}

// 指定文件跑 / watch 模式：行为与从前一致。
process.exit((await runVitest(vitestArguments, '默认', computeMaxWorkers().workers)).code);
