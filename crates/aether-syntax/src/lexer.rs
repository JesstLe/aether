use aether_diag::{DiagBag, Diagnostic, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Eof,
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    FStr(String), // f"hello {x}"
    Char(char),

    // Keywords
    KwFn,
    KwLet,
    KwVar,
    KwMut,
    KwConst,
    KwStatic,
    KwPub,
    KwUse,
    KwAs,
    KwStruct,
    KwEnum,
    KwTrait,
    KwImpl,
    KwFor,
    KwIn,
    KwIf,
    KwElse,
    KwWhile,
    KwLoop,
    KwMatch,
    KwReturn,
    KwBreak,
    KwContinue,
    KwBecome,
    KwTrue,
    KwFalse,
    KwAssert,
    KwType,
    KwEffect,
    KwPerform,
    KwHandle,
    KwWith,
    KwResume,
    KwRequires,
    KwEnsures,
    KwInvariant,
    KwPure,
    KwTake,
    KwTest,
    KwExtern,
    KwSpawn,
    KwParallelFor,
    KwDyn,
    KwSelfLower,

    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBrack,
    RBrack,
    Comma,
    Semi,
    Colon,
    ColonColon,
    Dot,
    DotDot,
    DotDotEq,
    Arrow,
    FatArrow,
    PipeGt,
    Question,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Amp,
    Pipe,
    Caret,
    Tilde,
    Bang,
    Shl,
    Shr,
    Eq,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    AmpEq,
    PipeEq,
    CaretEq,
    ShlEq,
    ShrEq,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub newline_before: bool,
}

pub fn lex(file_id: u32, src: &str, diags: &mut DiagBag) -> Vec<Token> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut tokens = Vec::with_capacity(n / 4 + 16);
    let mut saw_nl = false;

    while i < n {
        let b = bytes[i];
        // Whitespace
        if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
            if b == b'\n' {
                saw_nl = true;
            }
            i += 1;
            continue;
        }
        // Line comment
        if b == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            i += 2;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Block comment (nested!)
        if b == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            let mut depth = 1usize;
            while i < n && depth > 0 {
                if bytes[i] == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < n && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if depth > 0 {
                diags.push(
                    Diagnostic::error("E0001", "unterminated block comment")
                        .with_label(Span::new(file_id, start as u32, i as u32), "comment starts here"),
                );
            }
            continue;
        }

        let start = i;
        let nl = saw_nl;
        saw_nl = false;

        // Format string literal: f"..."
        if b == b'f' && i + 1 < n && bytes[i + 1] == b'"' {
            i += 2;
            let s = lex_string_body(file_id, src, &mut i, start, diags);
            tokens.push(Token {
                kind: TokenKind::FStr(s),
                span: Span::new(file_id, start as u32, i as u32),
                newline_before: nl,
            });
            continue;
        }

        // String literal
        if b == b'"' {
            i += 1;
            let s = lex_string_body(file_id, src, &mut i, start, diags);
            tokens.push(Token {
                kind: TokenKind::Str(s),
                span: Span::new(file_id, start as u32, i as u32),
                newline_before: nl,
            });
            continue;
        }

        // Char literal
        if b == b'\'' {
            i += 1;
            let ch = if i < n && bytes[i] == b'\\' {
                i += 1;
                lex_escape(file_id, src, &mut i, start, diags)
            } else if i < n {
                let c = src[i..].chars().next().unwrap();
                i += c.len_utf8();
                c
            } else {
                '\0'
            };
            if i < n && bytes[i] == b'\'' {
                i += 1;
            } else {
                diags.push(
                    Diagnostic::error("E0002", "unterminated character literal")
                        .with_label(Span::new(file_id, start as u32, i as u32), "expected closing `'`"),
                );
            }
            tokens.push(Token {
                kind: TokenKind::Char(ch),
                span: Span::new(file_id, start as u32, i as u32),
                newline_before: nl,
            });
            continue;
        }

        // Number literal (hex, bin, oct, int, float)
        if b.is_ascii_digit() {
            if b == b'0' && i + 1 < n && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B' | b'o' | b'O') {
                let radix = match bytes[i + 1] {
                    b'x' | b'X' => 16,
                    b'b' | b'B' => 2,
                    _ => 8,
                };
                i += 2;
                let mut val: u64 = 0;
                while i < n && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                    if bytes[i] != b'_' {
                        if let Some(d) = (bytes[i] as char).to_digit(radix) {
                            val = val.wrapping_mul(radix as u64).wrapping_add(d as u64);
                        } else {
                            diags.push(
                                Diagnostic::error("E0003", "invalid digit for numeric base")
                                    .with_label(Span::new(file_id, i as u32, (i + 1) as u32), "invalid digit"),
                            );
                        }
                    }
                    i += 1;
                }
                tokens.push(Token {
                    kind: TokenKind::Int(val as i64),
                    span: Span::new(file_id, start as u32, i as u32),
                    newline_before: nl,
                });
                continue;
            }

            let mut is_float = false;
            let mut buf = String::new();
            while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                if bytes[i] != b'_' {
                    buf.push(bytes[i] as char);
                }
                i += 1;
            }
            if i < n && bytes[i] == b'.' && i + 1 < n && bytes[i + 1].is_ascii_digit() {
                is_float = true;
                buf.push('.');
                i += 1;
                while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    if bytes[i] != b'_' {
                        buf.push(bytes[i] as char);
                    }
                    i += 1;
                }
            }
            if i < n && (bytes[i] == b'e' || bytes[i] == b'E') {
                is_float = true;
                buf.push('e');
                i += 1;
                if i < n && (bytes[i] == b'+' || bytes[i] == b'-') {
                    buf.push(bytes[i] as char);
                    i += 1;
                }
                while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    if bytes[i] != b'_' {
                        buf.push(bytes[i] as char);
                    }
                    i += 1;
                }
            }
            // Skip optional numeric suffix like _i64, u8, f64
            let kind = if is_float {
                let v: f64 = buf.parse().unwrap_or(0.0);
                TokenKind::Float(v)
            } else {
                let v: i64 = buf.parse::<u64>().map(|u| u as i64).unwrap_or(0);
                TokenKind::Int(v)
            };
            tokens.push(Token {
                kind,
                span: Span::new(file_id, start as u32, i as u32),
                newline_before: nl,
            });
            continue;
        }

        // Identifier / Keyword
        if b.is_ascii_alphabetic() || b == b'_' {
            i += 1;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            let kind = match word {
                "fn" => TokenKind::KwFn,
                "let" => TokenKind::KwLet,
                "var" => TokenKind::KwVar,
                "mut" => TokenKind::KwMut,
                "const" => TokenKind::KwConst,
                "static" => TokenKind::KwStatic,
                "pub" => TokenKind::KwPub,
                "use" => TokenKind::KwUse,
                "as" => TokenKind::KwAs,
                "struct" => TokenKind::KwStruct,
                "enum" => TokenKind::KwEnum,
                "trait" => TokenKind::KwTrait,
                "impl" => TokenKind::KwImpl,
                "for" => TokenKind::KwFor,
                "in" => TokenKind::KwIn,
                "if" => TokenKind::KwIf,
                "else" => TokenKind::KwElse,
                "while" => TokenKind::KwWhile,
                "loop" => TokenKind::KwLoop,
                "match" => TokenKind::KwMatch,
                "return" => TokenKind::KwReturn,
                "break" => TokenKind::KwBreak,
                "continue" => TokenKind::KwContinue,
                "become" => TokenKind::KwBecome,
                "true" => TokenKind::KwTrue,
                "false" => TokenKind::KwFalse,
                "assert" => TokenKind::KwAssert,
                "type" => TokenKind::KwType,
                "effect" => TokenKind::KwEffect,
                "perform" => TokenKind::KwPerform,
                "handle" => TokenKind::KwHandle,
                "with" => TokenKind::KwWith,
                "resume" => TokenKind::KwResume,
                "requires" => TokenKind::KwRequires,
                "ensures" => TokenKind::KwEnsures,
                "invariant" => TokenKind::KwInvariant,
                "pure" => TokenKind::KwPure,
                "take" => TokenKind::KwTake,
                "test" => TokenKind::KwTest,
                "extern" => TokenKind::KwExtern,
                "spawn" => TokenKind::KwSpawn,
                "parallel_for" => TokenKind::KwParallelFor,
                "dyn" => TokenKind::KwDyn,
                "self" => TokenKind::KwSelfLower,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token {
                kind,
                span: Span::new(file_id, start as u32, i as u32),
                newline_before: nl,
            });
            continue;
        }

        // Punctuation & Multi-char operators
        let b2 = if i + 1 < n { bytes[i + 1] } else { 0 };
        let b3 = if i + 2 < n { bytes[i + 2] } else { 0 };

        let (kind, len) = match (b, b2, b3) {
            (b'.', b'.', b'=') => (TokenKind::DotDotEq, 3),
            (b'<', b'<', b'=') => (TokenKind::ShlEq, 3),
            (b'>', b'>', b'=') => (TokenKind::ShrEq, 3),
            (b'.', b'.', _) => (TokenKind::DotDot, 2),
            (b':', b':', _) => (TokenKind::ColonColon, 2),
            (b'-', b'>', _) => (TokenKind::Arrow, 2),
            (b'=', b'>', _) => (TokenKind::FatArrow, 2),
            (b'|', b'>', _) => (TokenKind::PipeGt, 2),
            (b'<', b'<', _) => (TokenKind::Shl, 2),
            (b'>', b'>', _) => (TokenKind::Shr, 2),
            (b'=', b'=', _) => (TokenKind::EqEq, 2),
            (b'!', b'=', _) => (TokenKind::Ne, 2),
            (b'<', b'=', _) => (TokenKind::Le, 2),
            (b'>', b'=', _) => (TokenKind::Ge, 2),
            (b'&', b'&', _) => (TokenKind::AndAnd, 2),
            (b'|', b'|', _) => (TokenKind::OrOr, 2),
            (b'+', b'=', _) => (TokenKind::PlusEq, 2),
            (b'-', b'=', _) => (TokenKind::MinusEq, 2),
            (b'*', b'=', _) => (TokenKind::StarEq, 2),
            (b'/', b'=', _) => (TokenKind::SlashEq, 2),
            (b'%', b'=', _) => (TokenKind::PercentEq, 2),
            (b'&', b'=', _) => (TokenKind::AmpEq, 2),
            (b'|', b'=', _) => (TokenKind::PipeEq, 2),
            (b'^', b'=', _) => (TokenKind::CaretEq, 2),
            (b'(', _, _) => (TokenKind::LParen, 1),
            (b')', _, _) => (TokenKind::RParen, 1),
            (b'{', _, _) => (TokenKind::LBrace, 1),
            (b'}', _, _) => (TokenKind::RBrace, 1),
            (b'[', _, _) => (TokenKind::LBrack, 1),
            (b']', _, _) => (TokenKind::RBrack, 1),
            (b',', _, _) => (TokenKind::Comma, 1),
            (b';', _, _) => (TokenKind::Semi, 1),
            (b':', _, _) => (TokenKind::Colon, 1),
            (b'.', _, _) => (TokenKind::Dot, 1),
            (b'?', _, _) => (TokenKind::Question, 1),
            (b'+', _, _) => (TokenKind::Plus, 1),
            (b'-', _, _) => (TokenKind::Minus, 1),
            (b'*', _, _) => (TokenKind::Star, 1),
            (b'/', _, _) => (TokenKind::Slash, 1),
            (b'%', _, _) => (TokenKind::Percent, 1),
            (b'&', _, _) => (TokenKind::Amp, 1),
            (b'|', _, _) => (TokenKind::Pipe, 1),
            (b'^', _, _) => (TokenKind::Caret, 1),
            (b'~', _, _) => (TokenKind::Tilde, 1),
            (b'!', _, _) => (TokenKind::Bang, 1),
            (b'=', _, _) => (TokenKind::Eq, 1),
            (b'<', _, _) => (TokenKind::Lt, 1),
            (b'>', _, _) => (TokenKind::Gt, 1),
            _ => {
                diags.push(
                    Diagnostic::error("E0004", format!("unexpected character `{}`", b as char))
                        .with_label(Span::new(file_id, start as u32, (start + 1) as u32), "unknown token"),
                );
                i += 1;
                continue;
            }
        };
        i += len;
        tokens.push(Token {
            kind,
            span: Span::new(file_id, start as u32, i as u32),
            newline_before: nl,
        });
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(file_id, n as u32, n as u32),
        newline_before: true,
    });
    tokens
}

fn lex_string_body(
    file_id: u32,
    src: &str,
    i: &mut usize,
    start: usize,
    diags: &mut DiagBag,
) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut s = String::new();
    while *i < n {
        let b = bytes[*i];
        if b == b'"' {
            *i += 1;
            return s;
        }
        if b == b'\\' {
            *i += 1;
            s.push(lex_escape(file_id, src, i, start, diags));
        } else {
            let c = src[*i..].chars().next().unwrap();
            s.push(c);
            *i += c.len_utf8();
        }
    }
    diags.push(
        Diagnostic::error("E0005", "unterminated string literal")
            .with_label(Span::new(file_id, start as u32, *i as u32), "string starts here"),
    );
    s
}

fn lex_escape(
    file_id: u32,
    src: &str,
    i: &mut usize,
    start: usize,
    diags: &mut DiagBag,
) -> char {
    let bytes = src.as_bytes();
    if *i >= bytes.len() {
        return '\0';
    }
    let ch = bytes[*i];
    *i += 1;
    match ch {
        b'n' => '\n',
        b'r' => '\r',
        b't' => '\t',
        b'0' => '\0',
        b'\\' => '\\',
        b'"' => '"',
        b'\'' => '\'',
        b'x' => {
            if *i + 2 <= bytes.len() {
                if let Ok(v) = u8::from_str_radix(&src[*i..*i + 2], 16) {
                    *i += 2;
                    return v as char;
                }
            }
            diags.push(
                Diagnostic::error("E0006", "invalid \\x escape sequence")
                    .with_label(Span::new(file_id, start as u32, *i as u32), "invalid escape"),
            );
            '\0'
        }
        _ => ch as char,
    }
}
