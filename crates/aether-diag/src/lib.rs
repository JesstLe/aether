use std::fmt;

/// Byte-offset span within a source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub file_id: u32,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const DUMMY: Span = Span {
        file_id: 0,
        start: 0,
        end: 0,
    };

    pub fn new(file_id: u32, start: u32, end: u32) -> Self {
        Self { file_id, start, end }
    }

    pub fn merge(self, other: Span) -> Span {
        if self == Self::DUMMY {
            return other;
        }
        if other == Self::DUMMY {
            return self;
        }
        Span {
            file_id: self.file_id,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub id: u32,
    pub name: String,
    pub src: String,
    line_starts: Vec<u32>,
}

impl SourceFile {
    pub fn new(id: u32, name: impl Into<String>, src: impl Into<String>) -> Self {
        let src = src.into();
        let mut line_starts = vec![0u32];
        for (i, b) in src.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push((i + 1) as u32);
            }
        }
        Self {
            id,
            name: name.into(),
            src,
            line_starts,
        }
    }

    /// Returns 1-based (line, col).
    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let off = offset.min(self.src.len() as u32);
        let idx = match self.line_starts.binary_search(&off) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.line_starts[idx] as usize;
        let col = self.src[line_start..off as usize].chars().count() + 1;
        (idx + 1, col)
    }

    pub fn line_text(&self, line_1based: usize) -> &str {
        if line_1based == 0 || line_1based > self.line_starts.len() {
            return "";
        }
        let start = self.line_starts[line_1based - 1] as usize;
        let end = if line_1based < self.line_starts.len() {
            let e = self.line_starts[line_1based] as usize;
            e.saturating_sub(1)
        } else {
            self.src.len()
        };
        self.src[start..end.min(self.src.len())].trim_end_matches('\r')
    }
}

#[derive(Debug, Default, Clone)]
pub struct SourceMap {
    files: Vec<SourceFile>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_file(&mut self, name: impl Into<String>, src: impl Into<String>) -> u32 {
        let id = self.files.len() as u32;
        self.files.push(SourceFile::new(id, name, src));
        id
    }

    pub fn get(&self, id: u32) -> Option<&SourceFile> {
        self.files.get(id as usize)
    }

    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone)]
pub struct Label {
    pub span: Span,
    pub message: String,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub labels: Vec<Label>,
    pub notes: Vec<String>,
    pub counterexample: Option<Vec<(String, String)>>,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            counterexample: None,
            help: None,
        }
    }

    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code: code.into(),
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            counterexample: None,
            help: None,
        }
    }

    pub fn with_label(mut self, span: Span, msg: impl Into<String>) -> Self {
        self.labels.push(Label {
            span,
            message: msg.into(),
            is_primary: true,
        });
        self
    }

    pub fn with_secondary(mut self, span: Span, msg: impl Into<String>) -> Self {
        self.labels.push(Label {
            span,
            message: msg.into(),
            is_primary: false,
        });
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn with_counterexample(mut self, cx: Vec<(String, String)>) -> Self {
        if !cx.is_empty() {
            self.counterexample = Some(cx);
        }
        self
    }

    pub fn primary_span(&self) -> Span {
        self.labels
            .iter()
            .find(|l| l.is_primary)
            .or_else(|| self.labels.first())
            .map(|l| l.span)
            .unwrap_or(Span::DUMMY)
    }

    pub fn render(&self, sm: &SourceMap, color: bool) -> String {
        let mut out = String::new();
        let (c_red, c_yellow, c_cyan, c_blue, c_green, c_bold, c_reset) = if color {
            (
                "\x1b[1;31m",
                "\x1b[1;33m",
                "\x1b[1;36m",
                "\x1b[1;34m",
                "\x1b[1;32m",
                "\x1b[1m",
                "\x1b[0m",
            )
        } else {
            ("", "", "", "", "", "", "")
        };

        let (sev_str, sev_col) = match self.severity {
            Severity::Error => ("error", c_red),
            Severity::Warning => ("warning", c_yellow),
            Severity::Note => ("note", c_cyan),
        };

        out.push_str(&format!(
            "{sev_col}{sev_str}[{}]{c_reset}{c_bold}: {}{c_reset}\n",
            self.code, self.message
        ));

        for label in &self.labels {
            if let Some(file) = sm.get(label.span.file_id) {
                let (line, col) = file.line_col(label.span.start);
                let (_, end_col) = file.line_col(label.span.end.max(label.span.start + 1));
                let text = file.line_text(line);
                let gutter_w = line.to_string().len().max(2);
                let pad = " ".repeat(gutter_w);
                let arrow = if label.is_primary { "-->" } else { ":::" };
                out.push_str(&format!(
                    "{c_blue}{pad}{arrow}{c_reset} {}:{}:{}\n",
                    file.name, line, col
                ));
                out.push_str(&format!("{c_blue}{pad} |{c_reset}\n"));
                out.push_str(&format!(
                    "{c_blue}{:>w$} |{c_reset} {}\n",
                    line,
                    text,
                    w = gutter_w
                ));
                let caret_len = if end_col > col {
                    (end_col - col).min(text.len().saturating_sub(col - 1).max(1))
                } else {
                    1
                };
                let marker = if label.is_primary {
                    "^".repeat(caret_len.max(1))
                } else {
                    "-".repeat(caret_len.max(1))
                };
                let mcol = if label.is_primary { sev_col } else { c_blue };
                let spaces = " ".repeat(col.saturating_sub(1));
                out.push_str(&format!(
                    "{c_blue}{pad} |{c_reset} {spaces}{mcol}{marker} {}{c_reset}\n",
                    label.message
                ));
            }
        }

        if let Some(cx) = &self.counterexample {
            let pairs: Vec<String> = cx.iter().map(|(k, v)| format!("{k} = {v}")).collect();
            out.push_str(&format!(
                "  {c_yellow}= counterexample:{c_reset} {}\n",
                pairs.join(", ")
            ));
        }
        for n in &self.notes {
            out.push_str(&format!("  {c_cyan}= note:{c_reset} {n}\n"));
        }
        if let Some(h) = &self.help {
            out.push_str(&format!("  {c_green}= help:{c_reset} {h}\n"));
        }
        out
    }
}

#[derive(Debug, Default, Clone)]
pub struct DiagBag {
    pub diags: Vec<Diagnostic>,
}

impl DiagBag {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, d: Diagnostic) {
        self.diags.push(d);
    }

    pub fn has_errors(&self) -> bool {
        self.diags.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.diags
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    pub fn extend(&mut self, other: DiagBag) {
        self.diags.extend(other.diags);
    }

    pub fn render_all(&self, sm: &SourceMap, color: bool) -> String {
        let mut s = String::new();
        for d in &self.diags {
            s.push_str(&d.render(sm, color));
        }
        s
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}
