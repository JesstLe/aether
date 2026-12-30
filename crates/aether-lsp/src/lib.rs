use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};

use aether_diag::{DiagBag, Severity, SourceMap};
use aether_syntax::parse;
use aether_types::{CheckedProgram, check_program};
use aether_verify::{VerificationReport, verify_program};

struct DocAnalysis {
    src: String,
    sm: SourceMap,
    checked: CheckedProgram,
    verify: VerificationReport,
    diags: DiagBag,
}

/// Runs the Aether Language Server Protocol (LSP 3.17, JSON-RPC 2.0) over `reader`/`writer`.
/// Supports: initialize, didOpen, didChange, publishDiagnostics, hover (with Octagon×Congruence
/// proof bounds!), documentSymbol, definition, completion, shutdown/exit.
pub fn run_lsp_stdio() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    run_lsp(BufReader::new(stdin.lock()), stdout.lock())
}

pub fn run_lsp<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> std::io::Result<()> {
    let mut docs: BTreeMap<String, DocAnalysis> = BTreeMap::new();
    let mut shutdown_requested = false;

    while let Some(msg) = read_lsp_message(&mut reader)? {
        let method = json_get_str(&msg, "method").unwrap_or_default();
        let id = json_get_raw(&msg, "id");

        match method.as_str() {
            "initialize" => {
                let id_str = id.unwrap_or_else(|| "0".into());
                let resp = format!(
                    r#"{{"jsonrpc":"2.0","id":{id_str},"result":{{"capabilities":{{"textDocumentSync":1,"hoverProvider":true,"definitionProvider":true,"documentSymbolProvider":true,"completionProvider":{{"triggerCharacters":[".",":"]}}}},"serverInfo":{{"name":"aether-lsp","version":"1.0.0"}}}}}}"#
                );
                write_lsp_message(&mut writer, &resp)?;
            }
            "initialized" => {}
            "shutdown" => {
                shutdown_requested = true;
                let id_str = id.unwrap_or_else(|| "0".into());
                let resp = format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":null}}"#);
                write_lsp_message(&mut writer, &resp)?;
            }
            "exit" => {
                let _ = shutdown_requested;
                break;
            }
            "textDocument/didOpen" => {
                if let (Some(uri), Some(text)) = (json_get_str(&msg, "uri"), json_get_str(&msg, "text")) {
                    let analysis = analyze_doc(&uri, &text);
                    let notif = build_diagnostics_notification(&uri, &analysis);
                    docs.insert(uri, analysis);
                    write_lsp_message(&mut writer, &notif)?;
                }
            }
            "textDocument/didChange" => {
                if let (Some(uri), Some(text)) = (json_get_str(&msg, "uri"), json_get_str(&msg, "text")) {
                    let analysis = analyze_doc(&uri, &text);
                    let notif = build_diagnostics_notification(&uri, &analysis);
                    docs.insert(uri, analysis);
                    write_lsp_message(&mut writer, &notif)?;
                }
            }
            "textDocument/hover" => {
                let id_str = id.unwrap_or_else(|| "0".into());
                let uri = json_get_str(&msg, "uri").unwrap_or_default();
                let line = json_get_int(&msg, "line").unwrap_or(0) as usize;
                let ch = json_get_int(&msg, "character").unwrap_or(0) as usize;
                let content = docs.get(&uri).and_then(|d| compute_hover(d, line, ch));
                let resp = if let Some(md) = content {
                    format!(
                        r#"{{"jsonrpc":"2.0","id":{id_str},"result":{{"contents":{{"kind":"markdown","value":{}}}}}}}"#,
                        json_quote(&md)
                    )
                } else {
                    format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":null}}"#)
                };
                write_lsp_message(&mut writer, &resp)?;
            }
            "textDocument/documentSymbol" => {
                let id_str = id.unwrap_or_else(|| "0".into());
                let uri = json_get_str(&msg, "uri").unwrap_or_default();
                let syms = docs
                    .get(&uri)
                    .map(build_document_symbols)
                    .unwrap_or_else(|| "[]".into());
                let resp = format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":{syms}}}"#);
                write_lsp_message(&mut writer, &resp)?;
            }
            "textDocument/definition" => {
                let id_str = id.unwrap_or_else(|| "0".into());
                let uri = json_get_str(&msg, "uri").unwrap_or_default();
                let line = json_get_int(&msg, "line").unwrap_or(0) as usize;
                let ch = json_get_int(&msg, "character").unwrap_or(0) as usize;
                let loc = docs.get(&uri).and_then(|d| compute_definition(&uri, d, line, ch));
                let resp = if let Some(l) = loc {
                    format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":{l}}}"#)
                } else {
                    format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":null}}"#)
                };
                write_lsp_message(&mut writer, &resp)?;
            }
            "textDocument/completion" => {
                let id_str = id.unwrap_or_else(|| "0".into());
                let uri = json_get_str(&msg, "uri").unwrap_or_default();
                let items = build_completions(docs.get(&uri));
                let resp = format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":{items}}}"#);
                write_lsp_message(&mut writer, &resp)?;
            }
            _ => {
                if let Some(id_str) = id {
                    let resp = format!(r#"{{"jsonrpc":"2.0","id":{id_str},"result":null}}"#);
                    write_lsp_message(&mut writer, &resp)?;
                }
            }
        }
    }
    Ok(())
}

fn analyze_doc(uri: &str, text: &str) -> DocAnalysis {
    let mut sm = SourceMap::new();
    let fid = sm.add_file(uri.to_string(), text.to_string());
    let mut diags = DiagBag::new();
    let prog = parse(fid, text, &mut diags);
    let checked = check_program(prog, None, &mut sm, &mut diags);
    let verify = verify_program(&checked, &mut diags);
    DocAnalysis {
        src: text.to_string(),
        sm,
        checked,
        verify,
        diags,
    }
}

fn build_diagnostics_notification(uri: &str, doc: &DocAnalysis) -> String {
    let mut arr = String::from("[");
    let file = doc.sm.get(0);
    for (i, d) in doc.diags.diags.iter().enumerate() {
        if i > 0 {
            arr.push(',');
        }
        let sp = d.primary_span();
        let (sl, sc) = file.map(|f| f.line_col(sp.start)).unwrap_or((1, 1));
        let (el, ec) = file.map(|f| f.line_col(sp.end.max(sp.start + 1))).unwrap_or((1, 2));
        let sev = match d.severity {
            Severity::Error => 1,
            Severity::Warning => 2,
            Severity::Note => 3,
        };
        let mut msg = format!("[{}] {}", d.code, d.message);
        if let Some(cx) = &d.counterexample {
            let pairs: Vec<String> = cx.iter().map(|(k, v)| format!("{k}={v}")).collect();
            msg.push_str(&format!(" (counterexample: {})", pairs.join(", ")));
        }
        arr.push_str(&format!(
            r#"{{"range":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}},"severity":{sev},"source":"aether","message":{}}}"#,
            sl.saturating_sub(1),
            sc.saturating_sub(1),
            el.saturating_sub(1),
            ec.saturating_sub(1),
            json_quote(&msg),
        ));
    }
    arr.push(']');
    format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{{"uri":{},"diagnostics":{arr}}}}}"#,
        json_quote(uri)
    )
}

fn word_at(src: &str, line_0: usize, ch_0: usize) -> Option<String> {
    let line = src.lines().nth(line_0)?;
    let bytes = line.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let idx = ch_0.min(bytes.len().saturating_sub(1));
    let mut s = idx;
    while s > 0 && (bytes[s - 1].is_ascii_alphanumeric() || bytes[s - 1] == b'_') {
        s -= 1;
    }
    let mut e = idx;
    while e < bytes.len() && (bytes[e].is_ascii_alphanumeric() || bytes[e] == b'_') {
        e += 1;
    }
    if s < e {
        Some(line[s..e].to_string())
    } else {
        None
    }
}

fn compute_hover(doc: &DocAnalysis, line: usize, ch: usize) -> Option<String> {
    let word = word_at(&doc.src, line, ch)?;
    // 1. Check top-level symbols (fn, struct, enum, effect, type)
    if let Some(sym) = doc.checked.symbols.iter().find(|s| s.name == word) {
        let mut md = format!("```aether\n{} {} // {}\n```", sym.kind, sym.name, sym.ty_desc);
        if !sym.effects.is_empty() {
            md.push_str(&format!("\n\n**Effects:** `{}`", sym.effects.join(", ")));
        }
        if let Some(facts) = doc.verify.fn_facts.get(&word) {
            let pairs: Vec<String> = facts.iter().map(|(k, v)| format!("`{k} ∈ {v}`")).collect();
            md.push_str(&format!("\n\n**Octagon × Congruence Proofs:** {}", pairs.join(", ")));
        }
        return Some(md);
    }
    // 2. Check proved variable bounds from Octagon × Congruence verifier!
    for (fname, facts) in &doc.verify.fn_facts {
        if let Some(bound) = facts.get(&word) {
            return Some(format!(
                "```aether\nvar {word}\n```\n\n**Proved Invariant (in `{fname}`):** `{word} ∈ {bound}`"
            ));
        }
    }
    None
}

fn compute_definition(uri: &str, doc: &DocAnalysis, line: usize, ch: usize) -> Option<String> {
    let word = word_at(&doc.src, line, ch)?;
    let sym = doc.checked.symbols.iter().find(|s| s.name == word)?;
    let file = doc.sm.get(0)?;
    let (sl, sc) = file.line_col(sym.def_span.start);
    let (el, ec) = file.line_col(sym.def_span.end.max(sym.def_span.start + 1));
    Some(format!(
        r#"{{"uri":{},"range":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}}}}"#,
        json_quote(uri),
        sl.saturating_sub(1),
        sc.saturating_sub(1),
        el.saturating_sub(1),
        ec.saturating_sub(1),
    ))
}

fn build_document_symbols(doc: &DocAnalysis) -> String {
    let file = doc.sm.get(0);
    let mut out = String::from("[");
    for (i, sym) in doc.checked.symbols.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let kind = match sym.kind {
            "fn" => 12,
            "struct" => 23,
            "enum" => 10,
            "effect" => 11,
            _ => 5,
        };
        let (sl, sc) = file.map(|f| f.line_col(sym.def_span.start)).unwrap_or((1, 1));
        out.push_str(&format!(
            r#"{{"name":{},"kind":{kind},"range":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}},"selectionRange":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}}}}"#,
            json_quote(&sym.name),
            sl.saturating_sub(1),
            sc.saturating_sub(1),
            sl.saturating_sub(1),
            sc,
            sl.saturating_sub(1),
            sc.saturating_sub(1),
            sl.saturating_sub(1),
            sc,
        ));
    }
    out.push(']');
    out
}

fn build_completions(doc: Option<&DocAnalysis>) -> String {
    let mut items = vec![
        ("fn", 14),
        ("effect", 14),
        ("perform", 14),
        ("handle", 14),
        ("resume", 14),
        ("requires", 14),
        ("ensures", 14),
        ("invariant", 14),
        ("struct", 14),
        ("enum", 14),
        ("trait", 14),
        ("impl", 14),
        ("match", 14),
        ("become", 14),
        ("parallel_for", 14),
        ("spawn", 14),
    ];
    let mut owned = Vec::new();
    if let Some(d) = doc {
        for sym in &d.checked.symbols {
            owned.push((sym.name.clone(), 3));
        }
    }
    let mut out = String::from("[");
    let mut first = true;
    for (label, kind) in items.drain(..) {
        if !first {
            out.push(',');
        }
        first = false;
        out.push_str(&format!(r#"{{"label":{},"kind":{kind}}}"#, json_quote(label)));
    }
    for (label, kind) in owned {
        if !first {
            out.push(',');
        }
        first = false;
        out.push_str(&format!(r#"{{"label":{},"kind":{kind}}}"#, json_quote(&label)));
    }
    out.push(']');
    out
}

fn read_lsp_message<R: BufRead>(reader: &mut R) -> std::io::Result<Option<String>> {
    let mut content_len: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_len = rest.trim().parse::<usize>().ok();
        }
    }
    let len = content_len.unwrap_or(0);
    if len == 0 {
        return Ok(None);
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
}

fn write_lsp_message<W: Write>(writer: &mut W, body: &str) -> std::io::Result<()> {
    write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body)?;
    writer.flush()
}

fn json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_get_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)? + pat.len();
    let rest = &json[pos..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Some(out);
        }
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(x) => out.push(x),
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    None
}

fn json_get_raw(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)? + pat.len();
    let rest = &json[pos..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after
        .find(|c: char| matches!(c, ',' | '}' | ']' | ' ' | '\r' | '\n'))
        .unwrap_or(after.len());
    Some(after[..end].to_string())
}

fn json_get_int(json: &str, key: &str) -> Option<i64> {
    json_get_raw(json, key)?.parse::<i64>().ok()
}
