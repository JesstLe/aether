// bench/app_bench/scope_node.mjs — Idiomatic Node.js v24 AetherScope equivalent
import fs from 'fs';
import path from 'path';
import http from 'http';
import crypto from 'crypto';
import os from 'os';

const SKIP_DIRS = new Set(['.git','build','node_modules','target','.vs','__pycache__','.gemini']);
const BIN_EXTS = new Set(['exe','dll','png','jpg','wasm','obj','pdb','zip','ico','pdf']);
const HASH_CMT = new Set(['ps1','py','sh','toml']);

function startsKw(s, kw) {
  if (!s.startsWith(kw)) return false;
  if (s.length === kw.length) return true;
  const c = s.charCodeAt(kw.length);
  return c === 32 || c === 9 || c === 40;
}

function scanRepo(root, prevCount) {
  const t0 = performance.now();
  const files = [];
  function walk(absDir, relPrefix, depth) {
    if (depth > 16 || files.length >= 4000) return;
    let entries;
    try { entries = fs.readdirSync(absDir, { withFileTypes: true }); } catch { return; }
    for (const e of entries) {
      if (e.isDirectory()) {
        if (!SKIP_DIRS.has(e.name)) {
          walk(path.join(absDir, e.name), relPrefix ? relPrefix + '/' + e.name : e.name, depth + 1);
        }
      } else if (e.isFile()) {
        const full = path.join(absDir, e.name);
        const st = fs.statSync(full);
        const rel = relPrefix ? relPrefix + '/' + e.name : e.name;
        const dot = e.name.lastIndexOf('.');
        const ext = (dot >= 0 && dot + 1 < e.name.length) ? e.name.slice(dot + 1).toLowerCase() : 'other';
        let isText = (!BIN_EXTS.has(ext) && st.size <= 2097152) ? 1 : 0;
        const raw = fs.readFileSync(full);
        const sha = crypto.createHash('sha256').update(raw).digest('hex');
        let loc = 0, code = 0, blank = 0, comment = 0, fns = 0, lemmas = 0, types = 0;
        if (isText) {
          const lim = Math.min(raw.length, 512);
          for (let i = 0; i < lim; i++) { if (raw[i] === 0) { isText = 0; break; } }
        }
        if (isText) {
          const isHash = HASH_CMT.has(ext);
          const txt = raw.toString('utf8');
          let pos = 0;
          while (pos < txt.length) {
            let nl = txt.indexOf('\n', pos);
            if (nl < 0) nl = txt.length;
            let lend = (nl > pos && txt.charCodeAt(nl - 1) === 13) ? nl - 1 : nl;
            const line = txt.slice(pos, lend).replace(/^[ \t]+/, '');
            pos = nl + 1;
            loc++;
            if (!line.length) { blank++; }
            else if (line.startsWith('//') || (isHash && line.startsWith('#'))) { comment++; }
            else {
              code++;
              let sp = startsKw(line, 'pub') ? line.slice(3).replace(/^[ \t]+/, '') : line;
              if (startsKw(sp, 'fn') || startsKw(sp, 'func') || startsKw(sp, 'function')) fns++;
              else if (startsKw(sp, 'lemma')) lemmas++;
              else if (startsKw(sp, 'struct') || startsKw(sp, 'enum') || startsKw(sp, 'effect') || startsKw(sp, 'trait')) types++;
            }
          }
        }
        files.push({ path: rel, full, ext, size: st.size, is_text: isText, loc, code, blank, comment, fns, lemmas, types, sha256: sha });
      }
    }
  }
  walk(root, '', 0);
  const byPath = new Map();
  const extMap = new Map();
  const dirMap = new Map();
  let totalBytes = 0, totalLoc = 0, totalCode = 0, totalFns = 0, totalLemmas = 0, totalTypes = 0;
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    byPath.set(f.path, i);
    totalBytes += f.size; totalLoc += f.loc; totalCode += f.code;
    totalFns += f.fns; totalLemmas += f.lemmas; totalTypes += f.types;
    const es = extMap.get(f.ext) || { ext: f.ext, files: 0, code: 0, bytes: 0 };
    es.files++; es.code += f.code; es.bytes += f.size; extMap.set(f.ext, es);
    const sl = f.path.indexOf('/');
    const d = sl < 0 ? '(root)' : f.path.slice(0, sl);
    const ds = dirMap.get(d) || { dir: d, files: 0, code: 0, fns: 0 };
    ds.files++; ds.code += f.code; ds.fns += f.fns; dirMap.set(d, ds);
  }
  const exts = [...extMap.values()].sort((a, b) => (b.code - a.code) || (b.files - a.files));
  const dirs = [...dirMap.values()].sort((a, b) => b.code - a.code).slice(0, 12);
  return {
    root, files, byPath, scan_us: Math.round((performance.now() - t0) * 1000), scan_count: prevCount + 1,
    total_bytes: totalBytes, total_loc: totalLoc, total_code: totalCode,
    total_fns: totalFns, total_lemmas: totalLemmas, total_types: totalTypes, exts, dirs,
  };
}

function overviewObj(s, reqs) {
  return {
    engine: 'Node ' + process.version, root: s.root, cpus: os.cpus().length,
    scan_us: s.scan_us, scan_count: s.scan_count, requests_served: reqs,
    total_files: s.files.length, total_bytes: s.total_bytes, total_loc: s.total_loc,
    total_code: s.total_code, total_fns: s.total_fns, total_lemmas: s.total_lemmas,
    total_types: s.total_types, extensions: s.exts, directories: s.dirs,
  };
}

const args = process.argv.slice(2);
let root = process.cwd(), port = 8783, scanOnly = false;
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--dir' && i + 1 < args.length) root = args[++i];
  else if (args[i] === '--port' && i + 1 < args.length) port = Number(args[++i]);
  else if (args[i] === '--scan-only') scanOnly = true;
}

let snap = scanRepo(root, 0);
if (scanOnly) {
  console.log(JSON.stringify(overviewObj(snap, 0)));
  process.exit(0);
}

let reqs = 0;
const srv = http.createServer((req, res) => {
  reqs++;
  const u = new URL(req.url, `http://127.0.0.1:${port}`);
  if (req.method !== 'GET' && req.method !== 'POST') {
    res.writeHead(405, { 'Content-Type': 'application/json' }); res.end('{"error":"method_not_allowed"}'); return;
  }
  if (u.pathname === '/') {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' }); res.end('<!doctype html><html><body>AetherScope Node</body></html>'); return;
  }
  if (u.pathname === '/api/health') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ status: 'ok', engine: 'Node', requests_served: reqs, total_files: snap.files.length, scan_us: snap.scan_us }));
    return;
  }
  if (u.pathname === '/api/overview') {
    res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(overviewObj(snap, reqs))); return;
  }
  if (u.pathname === '/api/rescan') {
    snap = scanRepo(root, snap.scan_count);
    res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(overviewObj(snap, reqs))); return;
  }
  if (u.pathname === '/api/files') {
    const qv = (u.searchParams.get('q') || '').toLowerCase();
    const extQ = u.searchParams.get('ext') || '';
    const dirQ = u.searchParams.get('dir') || '';
    const sortQ = u.searchParams.get('sort') || 'code';
    let out = snap.files.filter(f => {
      if (extQ && extQ !== 'all' && f.ext !== extQ) return false;
      if (dirQ) {
        if (dirQ === '(root)') { if (f.path.includes('/')) return false; }
        else if (f.path !== dirQ && !f.path.startsWith(dirQ + '/')) return false;
      }
      if (qv && !f.path.toLowerCase().includes(qv) && !f.sha256.includes(qv)) return false;
      return true;
    });
    out.sort((a, b) => sortQ === 'size' ? b.size - a.size : sortQ === 'fns' ? b.fns - a.fns : sortQ === 'name' ? a.path.toLowerCase().localeCompare(b.path.toLowerCase()) : (b.code - a.code) || (b.loc - a.loc) || (b.size - a.size));
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ total: snap.files.length, matched: out.length, files: out.slice(0, 500) }));
    return;
  }
  if (u.pathname === '/api/file') {
    const p = u.searchParams.get('path') || '';
    if (!p) { res.writeHead(400); res.end('{"error":"missing_path_param"}'); return; }
    if (p.startsWith('/') || p.startsWith('\\') || p.includes('..') || p.includes(':')) { res.writeHead(403); res.end('{"error":"path_traversal_blocked"}'); return; }
    const idx = snap.byPath.get(p);
    if (idx === undefined) { res.writeHead(404); res.end('{"error":"file_not_found"}'); return; }
    const f = snap.files[idx];
    const raw = fs.readFileSync(f.full);
    const content = f.is_text ? raw.subarray(0, 262144).toString('utf8') : '[Binary]';
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ meta: f, symbols: [], truncated: false, content }));
    return;
  }
  res.writeHead(404); res.end('{"error":"not_found"}');
});
srv.listen(port, '127.0.0.1', () => console.log(`AetherScope-Node ready at http://127.0.0.1:${port}`));
