// bench/app_bench/load_driver.mjs — External HTTP/1.1 Benchmark Driver (measures cold startup, throughput, p50/p95, RSS & parity)
import { spawn } from 'child_process';
import { execSync } from 'child_process';

const [,, name, cmd, argsJson, portStr, targetDir] = process.argv;
const args = JSON.parse(argsJson);
const port = Number(portStr);

async function hit(path, closeConn) {
  const t0 = performance.now();
  const headers = closeConn ? { Connection: 'close' } : {};
  const r = await fetch(`http://127.0.0.1:${port}${path}`, { headers });
  const txt = await r.text();
  if (r.status !== 200) throw new Error(`${name} HTTP ${r.status} on ${path}`);
  return { ms: performance.now() - t0, txt };
}

function getRssMb(pid) {
  try {
    const out = execSync(`powershell -NoProfile -Command "(Get-Process -Id ${pid}).WorkingSet64"`, { encoding: 'utf8' }).trim();
    return Math.round((Number(out) / (1024 * 1024)) * 100) / 100;
  } catch { return -1; }
}

const tStart = performance.now();
const child = spawn(cmd, args, { stdio: ['ignore', 'pipe', 'pipe'] });
let stdout = '', stderr = '';
child.stdout.on('data', d => stdout += d.toString());
child.stderr.on('data', d => stderr += d.toString());

async function waitFirst200() {
  for (let i = 0; i < 400; i++) {
    try {
      const r = await fetch(`http://127.0.0.1:${port}/api/overview`, { headers: { Connection: 'close' } });
      if (r.status === 200) {
        const ms = performance.now() - tStart;
        const ov = await r.json();
        return { ms, ov };
      }
    } catch {}
    await new Promise(r => setTimeout(r, 5));
  }
  throw new Error(`${name} failed to serve within timeout. stdout=${stdout} stderr=${stderr}`);
}

const routes = [
  '/api/overview',
  '/api/files?ext=ae&sort=code',
  '/api/files?q=compiler',
  '/api/health',
];

async function runLoad(closeConn) {
  // 1 warmup batch of 20
  await Promise.all(Array.from({ length: 20 }, (_, i) => hit(routes[i % routes.length], closeConn)));
  const allMs = [];
  const t0 = performance.now();
  for (let b = 0; b < 10; b++) {
    const res = await Promise.all(Array.from({ length: 20 }, (_, i) => hit(routes[(b * 20 + i) % routes.length], closeConn)));
    for (const r of res) allMs.push(r.ms);
  }
  const totalMs = performance.now() - t0;
  allMs.sort((a, b) => a - b);
  return {
    reqs: 200,
    total_ms: Math.round(totalMs * 100) / 100,
    req_per_sec: Math.round((200 * 1000 / totalMs) * 10) / 10,
    p50_ms: Math.round(allMs[100] * 100) / 100,
    p95_ms: Math.round(allMs[190] * 100) / 100,
  };
}

try {
  const first = await waitFirst200();
  // Verify exact bin/aether.exe SHA-256 via /api/files?q=aether.exe
  const binRes = await hit('/api/files?q=aether.exe', true);
  const binObj = JSON.parse(binRes.txt).files.find(x => x.path === 'bin/aether.exe');
  const sha = binObj ? binObj.sha256 : '';

  const loadDefault = await runLoad(false);
  const loadClose = await runLoad(true);
  const rssMb = getRssMb(child.pid);

  child.kill();
  console.log(JSON.stringify({
    name,
    cold_server_first200_ms: Math.round(first.ms * 100) / 100,
    total_files: first.ov.total_files,
    total_code: first.ov.total_code,
    total_fns: first.ov.total_fns,
    bin_sha256: sha,
    rss_mb: rssMb,
    http_default: loadDefault,
    http_close: loadClose,
  }));
} catch (e) {
  try { child.kill(); } catch {}
  console.error(e);
  process.exit(1);
}
