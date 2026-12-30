// bench/app_bench/scope_rs.rs — Pure Rust stdlib-only AetherScope equivalent (rustc -C opt-level=3)
// Identical rules: 20-thread parallel scan, NIST FIPS 180-4 SHA-256, 8-worker HTTP/1.1 server, RFC 8259 JSON!
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct FileInfo {
    path: String,
    full: String,
    ext: String,
    size: u64,
    is_text: bool,
    loc: usize,
    code: usize,
    blank: usize,
    comment: usize,
    fns: usize,
    lemmas: usize,
    types: usize,
    sha256: String,
}

struct ExtStat { ext: String, files: usize, code: usize, bytes: u64 }
struct DirStat { dir: String, files: usize, code: usize, fns: usize }

struct Snapshot {
    root: String,
    files: Vec<FileInfo>,
    by_path: HashMap<String, usize>,
    scan_us: u128,
    scan_count: u64,
    total_bytes: u64,
    total_loc: usize,
    total_code: usize,
    total_fns: usize,
    total_lemmas: usize,
    total_types: usize,
    exts: Vec<ExtStat>,
    dirs: Vec<DirStat>,
}

const K256: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
];

fn sha256_hex(msg: &[u8]) -> String {
    let mut pad = Vec::with_capacity(msg.len() + 72);
    pad.extend_from_slice(msg);
    pad.push(0x80);
    while pad.len() % 64 != 56 { pad.push(0); }
    let bit_len = (msg.len() as u64) * 8;
    pad.extend_from_slice(&bit_len.to_be_bytes());
    let mut h: [u32; 8] = [
        0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19,
    ];
    let mut w = [0u32; 64];
    for chunk in pad.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for v in h { out.push_str(&format!("{:08x}", v)); }
    out
}

fn json_esc(out: &mut String, s: &str) {
    out.push('"');
    for b in s.bytes() {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            c if c < 32 => out.push_str(&format!("\\u00{:02x}", c)),
            _ => out.push(b as char),
        }
    }
    out.push('"');
}

fn starts_kw(s: &[u8], kw: &[u8]) -> bool {
    if !s.starts_with(kw) { return false; }
    if s.len() == kw.len() { return true; }
    matches!(s[kw.len()], b' ' | b'\t' | b'(')
}

fn analyze_file(f: &mut FileInfo) {
    let raw = fs::read(&f.full).unwrap_or_default();
    f.sha256 = sha256_hex(&raw);
    if !f.is_text { return; }
    if raw[..raw.len().min(512)].contains(&0) { f.is_text = false; return; }
    let is_hash = matches!(f.ext.as_str(), "ps1" | "py" | "sh" | "toml");
    let mut pos = 0usize;
    let n = raw.len();
    while pos < n {
        let lstart = pos;
        while pos < n && raw[pos] != b'\n' { pos += 1; }
        let mut lend = pos;
        if lend > lstart && raw[lend - 1] == b'\r' { lend -= 1; }
        if pos < n && raw[pos] == b'\n' { pos += 1; }
        f.loc += 1;
        let mut p = lstart;
        while p < lend && (raw[p] == b' ' || raw[p] == b'\t') { p += 1; }
        if p >= lend {
            f.blank += 1;
        } else if (p + 1 < lend && raw[p] == b'/' && raw[p + 1] == b'/') || (is_hash && raw[p] == b'#') {
            f.comment += 1;
        } else {
            f.code += 1;
            let mut line = &raw[p..lend];
            if starts_kw(line, b"pub") {
                line = &line[3..];
                while !line.is_empty() && (line[0] == b' ' || line[0] == b'\t') { line = &line[1..]; }
            }
            if starts_kw(line, b"fn") || starts_kw(line, b"func") || starts_kw(line, b"function") { f.fns += 1; }
            else if starts_kw(line, b"lemma") { f.lemmas += 1; }
            else if starts_kw(line, b"struct") || starts_kw(line, b"enum") || starts_kw(line, b"effect") || starts_kw(line, b"trait") { f.types += 1; }
        }
    }
}

fn walk_dir(abs_dir: &Path, rel_prefix: &str, depth: usize, out: &mut Vec<FileInfo>) {
    if depth > 16 || out.len() >= 4000 { return; }
    let Ok(rd) = fs::read_dir(abs_dir) else { return; };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(ft) = entry.file_type() else { continue; };
        if ft.is_dir() {
            if matches!(name.as_str(), ".git"|"build"|"node_modules"|"target"|".vs"|"__pycache__"|".gemini") { continue; }
            let sub_rel = if rel_prefix.is_empty() { name.clone() } else { format!("{}/{}", rel_prefix, name) };
            walk_dir(&entry.path(), &sub_rel, depth + 1, out);
        } else if ft.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let rel = if rel_prefix.is_empty() { name.clone() } else { format!("{}/{}", rel_prefix, name) };
            let ext = name.rfind('.').and_then(|i| if i + 1 < name.len() { Some(name[i+1..].to_ascii_lowercase()) } else { None }).unwrap_or_else(|| "other".to_string());
            let is_bin = matches!(ext.as_str(), "exe"|"dll"|"png"|"jpg"|"wasm"|"obj"|"pdb"|"zip"|"ico"|"pdf");
            out.push(FileInfo {
                path: rel, full: entry.path().to_string_lossy().into_owned(), ext, size,
                is_text: !is_bin && size <= 2097152,
                loc: 0, code: 0, blank: 0, comment: 0, fns: 0, lemmas: 0, types: 0, sha256: String::new(),
            });
        }
    }
}

fn scan_repo(root: &str, prev_count: u64) -> Snapshot {
    let t0 = Instant::now();
    let mut files = Vec::with_capacity(256);
    walk_dir(Path::new(root), "", 0, &mut files);
    let cpus = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let n = files.len();
    let workers = cpus.min(n.max(1));
    let chunk = (n + workers - 1) / workers;
    if chunk > 0 {
        thread::scope(|s| {
            for slice in files.chunks_mut(chunk) {
                s.spawn(move || { for f in slice.iter_mut() { analyze_file(f); } });
            }
        });
    }
    let mut by_path = HashMap::with_capacity(n);
    let mut ext_map: HashMap<String, (usize, usize, u64)> = HashMap::new();
    let mut dir_map: HashMap<String, (usize, usize, usize)> = HashMap::new();
    let (mut tb, mut tl, mut tc, mut tf, mut tlem, mut tty) = (0u64, 0, 0, 0, 0, 0);
    for (i, f) in files.iter().enumerate() {
        by_path.insert(f.path.clone(), i);
        tb += f.size; tl += f.loc; tc += f.code; tf += f.fns; tlem += f.lemmas; tty += f.types;
        let e = ext_map.entry(f.ext.clone()).or_insert((0, 0, 0));
        e.0 += 1; e.1 += f.code; e.2 += f.size;
        let d = f.path.find('/').map(|k| f.path[..k].to_string()).unwrap_or_else(|| "(root)".to_string());
        let dm = dir_map.entry(d).or_insert((0, 0, 0));
        dm.0 += 1; dm.1 += f.code; dm.2 += f.fns;
    }
    let mut exts: Vec<ExtStat> = ext_map.into_iter().map(|(ext, (files, code, bytes))| ExtStat { ext, files, code, bytes }).collect();
    exts.sort_by(|a, b| b.code.cmp(&a.code).then(b.files.cmp(&a.files)));
    let mut dirs: Vec<DirStat> = dir_map.into_iter().map(|(dir, (files, code, fns))| DirStat { dir, files, code, fns }).collect();
    dirs.sort_by(|a, b| b.code.cmp(&a.code));
    dirs.truncate(12);
    Snapshot {
        root: root.to_string(), files, by_path, scan_us: t0.elapsed().as_micros(), scan_count: prev_count + 1,
        total_bytes: tb, total_loc: tl, total_code: tc, total_fns: tf, total_lemmas: tlem, total_types: tty, exts, dirs,
    }
}

fn push_file_json(out: &mut String, f: &FileInfo) {
    out.push_str("{\"path\":"); json_esc(out, &f.path);
    out.push_str(",\"ext\":"); json_esc(out, &f.ext);
    out.push_str(&format!(",\"size\":{},\"is_text\":{},\"loc\":{},\"code\":{},\"blank\":{},\"comment\":{},\"fns\":{},\"lemmas\":{},\"types\":{},\"sha256\":\"{}\"}}",
        f.size, if f.is_text { 1 } else { 0 }, f.loc, f.code, f.blank, f.comment, f.fns, f.lemmas, f.types, f.sha256));
}

fn overview_json(s: &Snapshot, reqs: u64) -> String {
    let cpus = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut out = String::with_capacity(4096);
    out.push_str("{\"engine\":\"Rust 1.98 -O3\",\"root\":"); json_esc(&mut out, &s.root);
    out.push_str(&format!(",\"cpus\":{},\"scan_us\":{},\"scan_count\":{},\"requests_served\":{},\"total_files\":{},\"total_bytes\":{},\"total_loc\":{},\"total_code\":{},\"total_fns\":{},\"total_lemmas\":{},\"total_types\":{},\"extensions\":[",
        cpus, s.scan_us, s.scan_count, reqs, s.files.len(), s.total_bytes, s.total_loc, s.total_code, s.total_fns, s.total_lemmas, s.total_types));
    for (i, e) in s.exts.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str("{\"ext\":"); json_esc(&mut out, &e.ext);
        out.push_str(&format!(",\"files\":{},\"code\":{},\"bytes\":{}}}", e.files, e.code, e.bytes));
    }
    out.push_str("],\"directories\":[");
    for (i, d) in s.dirs.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str("{\"dir\":"); json_esc(&mut out, &d.dir);
        out.push_str(&format!(",\"files\":{},\"code\":{},\"fns\":{}}}", d.files, d.code, d.fns));
    }
    out.push_str("]}");
    out
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'+' { out.push(b' '); i += 1; }
        else if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i+1..i+3], 16) { out.push(v); i += 3; }
            else { out.push(b[i]); i += 1; }
        } else { out.push(b[i]); i += 1; }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn qparam(target: &str, key: &str) -> String {
    let Some(qi) = target.find('?') else { return String::new(); };
    for part in target[qi+1..].split('&') {
        if let Some((k, v)) = part.split_once('=') {
            if k == key { return url_decode(v); }
        }
    }
    String::new()
}

fn send_http(mut st: TcpStream, status: &str, ct: &str, body: &[u8]) {
    let hdr = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", status, ct, body.len());
    let _ = st.write_all(hdr.as_bytes());
    let _ = st.write_all(body);
    let _ = st.shutdown(Shutdown::Write);
}

fn handle_client(mut st: TcpStream, state: &Arc<RwLock<Snapshot>>, reqs: &Arc<Mutex<u64>>, root: &str) {
    let _ = st.set_read_timeout(Some(Duration::from_secs(4)));
    let mut buf = [0u8; 8192];
    let n = st.read(&mut buf).unwrap_or(0);
    if n == 0 { return; }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut it = req.lines().next().unwrap_or("").split_whitespace();
    let method = it.next().unwrap_or("");
    let target = it.next().unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/");
    let rcnt = { let mut g = reqs.lock().unwrap(); *g += 1; *g };
    if method != "GET" && method != "POST" { send_http(st, "405 Method Not Allowed", "application/json", b"{\"error\":\"method_not_allowed\"}"); return; }
    match path {
        "/" => send_http(st, "200 OK", "text/html; charset=utf-8", b"<!doctype html><html><head><title>AetherScope Rust</title></head><body><h1>AetherScope Rust</h1></body></html>"),
        "/api/health" => {
            let s = state.read().unwrap();
            let b = format!("{{\"status\":\"ok\",\"engine\":\"Rust\",\"requests_served\":{},\"total_files\":{},\"scan_us\":{}}}", rcnt, s.files.len(), s.scan_us);
            send_http(st, "200 OK", "application/json; charset=utf-8", b.as_bytes());
        }
        "/api/overview" => {
            let s = state.read().unwrap();
            send_http(st, "200 OK", "application/json; charset=utf-8", overview_json(&s, rcnt).as_bytes());
        }
        "/api/rescan" => {
            let mut s = state.write().unwrap();
            *s = scan_repo(root, s.scan_count);
            send_http(st, "200 OK", "application/json; charset=utf-8", overview_json(&s, rcnt).as_bytes());
        }
        "/api/files" => {
            let qv = qparam(target, "q").to_ascii_lowercase();
            let ext_q = qparam(target, "ext");
            let dir_q = qparam(target, "dir");
            let sort_q = qparam(target, "sort");
            let s = state.read().unwrap();
            let mut matched: Vec<&FileInfo> = s.files.iter().filter(|f| {
                if !ext_q.is_empty() && ext_q != "all" && f.ext != ext_q { return false; }
                if !dir_q.is_empty() {
                    if dir_q == "(root)" { if f.path.contains('/') { return false; } }
                    else if f.path != dir_q && !f.path.starts_with(&format!("{}/", dir_q)) { return false; }
                }
                if !qv.is_empty() && !f.path.to_ascii_lowercase().contains(&qv) && !f.sha256.contains(&qv) { return false; }
                true
            }).collect();
            matched.sort_by(|a, b| match sort_q.as_str() {
                "size" => b.size.cmp(&a.size),
                "fns" => b.fns.cmp(&a.fns),
                "name" => a.path.to_ascii_lowercase().cmp(&b.path.to_ascii_lowercase()),
                _ => b.code.cmp(&a.code).then(b.loc.cmp(&a.loc)).then(b.size.cmp(&a.size)),
            });
            let mut out = format!("{{\"total\":{},\"matched\":{},\"files\":[", s.files.len(), matched.len());
            for (i, f) in matched.iter().take(500).enumerate() {
                if i > 0 { out.push(','); }
                push_file_json(&mut out, f);
            }
            out.push_str("]}");
            send_http(st, "200 OK", "application/json; charset=utf-8", out.as_bytes());
        }
        "/api/file" => {
            let p = qparam(target, "path");
            if p.is_empty() { send_http(st, "400 Bad Request", "application/json", b"{\"error\":\"missing_path_param\"}"); return; }
            if p.starts_with('/') || p.starts_with('\\') || p.contains("..") || p.contains(':') { send_http(st, "403 Forbidden", "application/json", b"{\"error\":\"path_traversal_blocked\"}"); return; }
            let s = state.read().unwrap();
            let Some(&idx) = s.by_path.get(&p) else { send_http(st, "404 Not Found", "application/json", b"{\"error\":\"file_not_found\"}"); return; };
            let f = &s.files[idx];
            let raw = fs::read(&f.full).unwrap_or_default();
            let mut out = String::with_capacity(8192);
            out.push_str("{\"meta\":"); push_file_json(&mut out, f);
            out.push_str(",\"symbols\":[],\"truncated\":false,\"content\":");
            let txt = if f.is_text { String::from_utf8_lossy(&raw[..raw.len().min(262144)]).into_owned() } else { "[Binary]".to_string() };
            json_esc(&mut out, &txt);
            out.push('}');
            send_http(st, "200 OK", "application/json; charset=utf-8", out.as_bytes());
        }
        _ => send_http(st, "404 Not Found", "application/json", b"{\"error\":\"not_found\"}"),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut root = env::current_dir().unwrap().to_string_lossy().into_owned();
    let mut port: u16 = 8782;
    let mut scan_only = false;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--dir" && i + 1 < args.len() { i += 1; root = args[i].clone(); }
        else if args[i] == "--port" && i + 1 < args.len() { i += 1; port = args[i].parse().unwrap_or(8782); }
        else if args[i] == "--scan-only" { scan_only = true; }
        i += 1;
    }
    let snap = scan_repo(&root, 0);
    if scan_only {
        println!("{}", overview_json(&snap, 0));
        return;
    }
    let state = Arc::new(RwLock::new(snap));
    let reqs = Arc::new(Mutex::new(0u64));
    let (tx, rx) = mpsc::channel::<TcpStream>();
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..8 {
        let rx = Arc::clone(&rx);
        let st = Arc::clone(&state);
        let rq = Arc::clone(&reqs);
        let rt = root.clone();
        thread::spawn(move || loop {
            let Ok(stream) = rx.lock().unwrap().recv() else { break; };
            handle_client(stream, &st, &rq, &rt);
        });
    }
    let ln = TcpListener::bind(("127.0.0.1", port)).unwrap();
    println!("AetherScope-Rust ready at http://127.0.0.1:{}", port);
    for stream in ln.incoming().flatten() { let _ = tx.send(stream); }
}
