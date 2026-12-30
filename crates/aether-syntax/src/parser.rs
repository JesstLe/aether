use aether_diag::{DiagBag, Diagnostic, Span};

use crate::ast::*;
use crate::lexer::{Token, TokenKind, lex};

pub fn parse(file_id: u32, src: &str, diags: &mut DiagBag) -> Program {
    let tokens = lex(file_id, src, diags);
    let mut p = Parser {
        file_id,
        tokens,
        pos: 0,
        diags,
        no_struct_lit: false,
    };
    p.parse_program()
}

struct Parser<'a> {
    file_id: u32,
    tokens: Vec<Token>,
    pos: usize,
    diags: &'a mut DiagBag,
    no_struct_lit: bool,
}

impl<'a> Parser<'a> {
    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek(&self, offset: usize) -> &Token {
        let idx = (self.pos + offset).min(self.tokens.len() - 1);
        &self.tokens[idx]
    }

    fn cur_span(&self) -> Span {
        self.cur().span
    }

    fn bump(&mut self) -> Token {
        let tok = self.cur().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn eat(&mut self, k: &TokenKind) -> bool {
        if &self.cur().kind == k {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, k: &TokenKind, what: &str) -> Span {
        if &self.cur().kind == k {
            self.bump().span
        } else {
            let sp = self.cur_span();
            self.diags.push(
                Diagnostic::error("E0100", format!("expected {what}, found `{:?}`", self.cur().kind))
                    .with_label(sp, format!("expected {what} here")),
            );
            sp
        }
    }

    fn expect_ident(&mut self, what: &str) -> (String, Span) {
        match &self.cur().kind {
            TokenKind::Ident(s) => {
                let name = s.clone();
                let sp = self.bump().span;
                (name, sp)
            }
            TokenKind::KwSelfLower => {
                let sp = self.bump().span;
                ("self".to_string(), sp)
            }
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0101", format!("expected {what}"))
                        .with_label(sp, format!("expected {what}")),
                );
                ("<error>".to_string(), sp)
            }
        }
    }

    fn parse_program(&mut self) -> Program {
        let mut items = Vec::new();
        while self.cur().kind != TokenKind::Eof {
            while self.eat(&TokenKind::Semi) {}
            if self.cur().kind == TokenKind::Eof {
                break;
            }
            if let Some(it) = self.parse_item() {
                items.push(it);
            } else {
                self.bump();
            }
        }
        Program { items }
    }

    fn parse_item(&mut self) -> Option<Item> {
        let start = self.cur_span();
        let is_pub = self.eat(&TokenKind::KwPub);
        let kind = match self.cur().kind {
            TokenKind::KwUse => ItemKind::Use(self.parse_use()),
            TokenKind::KwConst => ItemKind::Const(self.parse_const()),
            TokenKind::KwStatic => ItemKind::Static(self.parse_static()),
            TokenKind::KwType => ItemKind::TypeAlias(self.parse_type_alias()),
            TokenKind::KwEffect => ItemKind::Effect(self.parse_effect()),
            TokenKind::KwTrait => ItemKind::Trait(self.parse_trait()),
            TokenKind::KwStruct => ItemKind::Struct(self.parse_struct()),
            TokenKind::KwEnum => ItemKind::Enum(self.parse_enum()),
            TokenKind::KwImpl => ItemKind::Impl(self.parse_impl()),
            TokenKind::KwFn => ItemKind::Fn(self.parse_fn(is_pub)),
            TokenKind::KwTest => ItemKind::Test(self.parse_test()),
            TokenKind::KwExtern => ItemKind::ExternFn(self.parse_extern_fn()),
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0102", format!("unexpected token `{:?}` at top level", self.cur().kind))
                        .with_label(sp, "expected item (`fn`, `struct`, `enum`, `effect`, `trait`, `impl`, `use`, `const`, `type`, `test`)"),
                );
                return None;
            }
        };
        let end = self.cur_span();
        Some(Item {
            kind,
            span: start.merge(end),
            is_pub,
        })
    }

    fn parse_use(&mut self) -> UseDecl {
        let start = self.expect(&TokenKind::KwUse, "`use`");
        let mut path = Vec::new();
        let (first, _) = self.expect_ident("module name");
        path.push(first);
        let mut items = Vec::new();
        let mut alias = None;
        while self.eat(&TokenKind::Dot) || self.eat(&TokenKind::ColonColon) {
            if self.eat(&TokenKind::LBrace) {
                while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
                    let (sym, _) = self.expect_ident("imported symbol");
                    items.push(sym);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBrace, "`}`");
                break;
            } else {
                let (seg, _) = self.expect_ident("module segment");
                path.push(seg);
            }
        }
        if self.eat(&TokenKind::KwAs) {
            let (al, _) = self.expect_ident("alias name");
            alias = Some(al);
        }
        let end = self.cur_span();
        self.eat(&TokenKind::Semi);
        UseDecl {
            path,
            alias,
            items,
            span: start.merge(end),
        }
    }

    fn parse_const(&mut self) -> ConstDecl {
        let start = self.expect(&TokenKind::KwConst, "`const`");
        let (name, _) = self.expect_ident("constant name");
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.parse_type())
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "`=`");
        let value = self.parse_expr();
        let span = start.merge(value.span);
        self.eat(&TokenKind::Semi);
        ConstDecl { name, ty, value, span }
    }

    fn parse_static(&mut self) -> StaticDecl {
        let start = self.expect(&TokenKind::KwStatic, "`static`");
        let is_mut = self.eat(&TokenKind::KwMut);
        let (name, _) = self.expect_ident("static name");
        self.expect(&TokenKind::Colon, "`:`");
        let ty = self.parse_type();
        self.expect(&TokenKind::Eq, "`=`");
        let value = self.parse_expr();
        let span = start.merge(value.span);
        self.eat(&TokenKind::Semi);
        StaticDecl {
            name,
            is_mut,
            ty,
            value,
            span,
        }
    }

    fn parse_type_alias(&mut self) -> TypeAliasDecl {
        let start = self.expect(&TokenKind::KwType, "`type`");
        let (name, _) = self.expect_ident("type alias name");
        let generics = self.parse_generic_params();
        self.expect(&TokenKind::Eq, "`=`");
        let ty = self.parse_type();
        let span = start.merge(ty.span);
        self.eat(&TokenKind::Semi);
        TypeAliasDecl {
            name,
            generics,
            ty,
            span,
        }
    }

    fn parse_generic_params(&mut self) -> Vec<GenericParam> {
        let mut params = Vec::new();
        if !self.eat(&TokenKind::LBrack) {
            return params;
        }
        while !matches!(self.cur().kind, TokenKind::RBrack | TokenKind::Eof) {
            let (name, sp) = self.expect_ident("type parameter");
            let mut bounds = Vec::new();
            if self.eat(&TokenKind::Colon) {
                loop {
                    let (b, _) = self.expect_ident("trait bound");
                    bounds.push(b);
                    if !self.eat(&TokenKind::Plus) {
                        break;
                    }
                }
            }
            params.push(GenericParam { name, bounds, span: sp });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrack, "`]`");
        params
    }

    fn parse_effect(&mut self) -> EffectDecl {
        let start = self.expect(&TokenKind::KwEffect, "`effect`");
        let (name, _) = self.expect_ident("effect name");
        let generics = self.parse_generic_params();
        self.expect(&TokenKind::LBrace, "`{`");
        let mut ops = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let op_start = self.expect(&TokenKind::KwFn, "`fn`");
            let (op_name, _) = self.expect_ident("operation name");
            let params = self.parse_params();
            let ret = if self.eat(&TokenKind::Arrow) {
                self.parse_type()
            } else {
                TypeExpr {
                    kind: TypeKind::Unit,
                    span: self.cur_span(),
                }
            };
            let op_end = ret.span;
            self.eat(&TokenKind::Semi);
            ops.push(EffectOp {
                name: op_name,
                params,
                ret,
                span: op_start.merge(op_end),
            });
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        EffectDecl {
            name,
            generics,
            ops,
            span: start.merge(end),
        }
    }

    fn parse_trait(&mut self) -> TraitDecl {
        let start = self.expect(&TokenKind::KwTrait, "`trait`");
        let (name, _) = self.expect_ident("trait name");
        let generics = self.parse_generic_params();
        self.expect(&TokenKind::LBrace, "`{`");
        let mut methods = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let m_start = self.expect(&TokenKind::KwFn, "`fn`");
            let (m_name, _) = self.expect_ident("method name");
            let params = self.parse_params();
            let ret = if self.eat(&TokenKind::Arrow) {
                self.parse_type()
            } else {
                TypeExpr {
                    kind: TypeKind::Unit,
                    span: self.cur_span(),
                }
            };
            let default_body = if self.cur().kind == TokenKind::LBrace {
                Some(self.parse_block())
            } else {
                self.eat(&TokenKind::Semi);
                None
            };
            let m_end = self.cur_span();
            methods.push(TraitMethod {
                name: m_name,
                params,
                ret,
                default_body,
                span: m_start.merge(m_end),
            });
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        TraitDecl {
            name,
            generics,
            methods,
            span: start.merge(end),
        }
    }

    fn parse_struct(&mut self) -> StructDecl {
        let start = self.expect(&TokenKind::KwStruct, "`struct`");
        let (name, _) = self.expect_ident("struct name");
        let generics = self.parse_generic_params();
        self.expect(&TokenKind::LBrace, "`{`");
        let mut fields = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let f_start = self.cur_span();
            let is_pub = self.eat(&TokenKind::KwPub);
            let (fname, _) = self.expect_ident("field name");
            self.expect(&TokenKind::Colon, "`:`");
            let ty = self.parse_type();
            let f_end = ty.span;
            fields.push(FieldDecl {
                name: fname,
                ty,
                is_pub,
                span: f_start.merge(f_end),
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        StructDecl {
            name,
            generics,
            fields,
            span: start.merge(end),
        }
    }

    fn parse_enum(&mut self) -> EnumDecl {
        let start = self.expect(&TokenKind::KwEnum, "`enum`");
        let (name, _) = self.expect_ident("enum name");
        let generics = self.parse_generic_params();
        self.expect(&TokenKind::LBrace, "`{`");
        let mut variants = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let (vname, v_start) = self.expect_ident("variant name");
            let kind = if self.eat(&TokenKind::LParen) {
                let mut tys = Vec::new();
                while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                    tys.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
                VariantKind::Tuple(tys)
            } else if self.eat(&TokenKind::LBrace) {
                let mut fields = Vec::new();
                while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
                    let (fnm, fsp) = self.expect_ident("field name");
                    self.expect(&TokenKind::Colon, "`:`");
                    let ty = self.parse_type();
                    let end = ty.span;
                    fields.push(FieldDecl {
                        name: fnm,
                        ty,
                        is_pub: true,
                        span: fsp.merge(end),
                    });
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBrace, "`}`");
                VariantKind::Struct(fields)
            } else {
                VariantKind::Unit
            };
            let v_end = self.cur_span();
            variants.push(VariantDecl {
                name: vname,
                kind,
                span: v_start.merge(v_end),
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        EnumDecl {
            name,
            generics,
            variants,
            span: start.merge(end),
        }
    }

    fn parse_impl(&mut self) -> ImplDecl {
        let start = self.expect(&TokenKind::KwImpl, "`impl`");
        let generics = self.parse_generic_params();
        let (first_name, _) = self.expect_ident("type or trait name");
        let mut first_args = Vec::new();
        if self.cur().kind == TokenKind::LBrack {
            first_args = self.parse_type_args();
        }
        let (trait_name, target_name, target_args) = if self.eat(&TokenKind::KwFor) {
            let (tname, _) = self.expect_ident("target type name");
            let targs = if self.cur().kind == TokenKind::LBrack {
                self.parse_type_args()
            } else {
                Vec::new()
            };
            (Some(first_name), tname, targs)
        } else {
            (None, first_name, first_args)
        };
        self.expect(&TokenKind::LBrace, "`{`");
        let mut methods = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let is_pub = self.eat(&TokenKind::KwPub);
            methods.push(self.parse_fn(is_pub));
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        ImplDecl {
            generics,
            trait_name,
            target_name,
            target_args,
            methods,
            span: start.merge(end),
        }
    }

    fn parse_fn(&mut self, is_pub: bool) -> FnDecl {
        let start = self.expect(&TokenKind::KwFn, "`fn`");
        let (name, _) = self.expect_ident("function name");
        let generics = self.parse_generic_params();
        let params = self.parse_params();
        let ret = if self.eat(&TokenKind::Arrow) {
            self.parse_type()
        } else {
            TypeExpr {
                kind: TypeKind::Unit,
                span: self.cur_span(),
            }
        };

        let mut effects = Vec::new();
        let mut is_pure = false;
        let mut requires = Vec::new();
        let mut ensures = Vec::new();

        loop {
            if self.eat(&TokenKind::KwWith) {
                loop {
                    if self.eat(&TokenKind::KwPure) {
                        is_pure = true;
                    } else {
                        let (mut eff_name, eff_start) = self.expect_ident("effect name");
                        while self.eat(&TokenKind::Dot) {
                            let (seg, _) = self.expect_ident("effect segment");
                            eff_name.push('.');
                            eff_name.push_str(&seg);
                        }
                        let args = if self.cur().kind == TokenKind::LBrack {
                            self.parse_type_args()
                        } else {
                            Vec::new()
                        };
                        effects.push(EffectRef {
                            name: eff_name,
                            args,
                            span: eff_start.merge(self.cur_span()),
                        });
                    }
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
            } else if self.eat(&TokenKind::KwRequires) {
                let prev = self.no_struct_lit;
                self.no_struct_lit = true;
                loop {
                    requires.push(self.parse_expr());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.no_struct_lit = prev;
            } else if self.eat(&TokenKind::KwEnsures) {
                let prev = self.no_struct_lit;
                self.no_struct_lit = true;
                loop {
                    ensures.push(self.parse_expr());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.no_struct_lit = prev;
            } else {
                break;
            }
        }

        let body = self.parse_block();
        let span = start.merge(body.span);
        FnDecl {
            name,
            is_pub,
            generics,
            params,
            ret,
            effects,
            is_pure,
            requires,
            ensures,
            body,
            span,
        }
    }

    fn parse_extern_fn(&mut self) -> ExternFnDecl {
        let start = self.expect(&TokenKind::KwExtern, "`extern`");
        let abi = match &self.cur().kind {
            TokenKind::Str(s) => {
                let a = s.clone();
                self.bump();
                a
            }
            _ => "C".to_string(),
        };
        self.expect(&TokenKind::KwFn, "`fn`");
        let (name, _) = self.expect_ident("extern function name");
        let params = self.parse_params();
        let ret = if self.eat(&TokenKind::Arrow) {
            self.parse_type()
        } else {
            TypeExpr {
                kind: TypeKind::Unit,
                span: self.cur_span(),
            }
        };
        let end = ret.span;
        self.eat(&TokenKind::Semi);
        ExternFnDecl {
            abi,
            name,
            params,
            ret,
            span: start.merge(end),
        }
    }

    fn parse_test(&mut self) -> TestDecl {
        let start = self.expect(&TokenKind::KwTest, "`test`");
        let name = match &self.cur().kind {
            TokenKind::Str(s) => {
                let n = s.clone();
                self.bump();
                n
            }
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0103", "expected test name string literal")
                        .with_label(sp, "expected string"),
                );
                "unnamed".to_string()
            }
        };
        let body = self.parse_block();
        let span = start.merge(body.span);
        TestDecl { name, body, span }
    }

    fn parse_params(&mut self) -> Vec<Param> {
        self.expect(&TokenKind::LParen, "`(`");
        let mut params = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
            let p_start = self.cur_span();
            if self.cur().kind == TokenKind::Amp {
                self.bump();
                let is_mut = self.eat(&TokenKind::KwMut);
                let sp = self.expect(&TokenKind::KwSelfLower, "`self`");
                params.push(Param {
                    name: "self".to_string(),
                    ty: TypeExpr {
                        kind: TypeKind::Ref {
                            is_mut,
                            inner: Box::new(TypeExpr {
                                kind: TypeKind::Named {
                                    name: "Self".to_string(),
                                    args: Vec::new(),
                                },
                                span: sp,
                            }),
                        },
                        span: p_start.merge(sp),
                    },
                    is_mut,
                    self_kind: if is_mut { SelfKind::MutRef } else { SelfKind::Ref },
                    span: p_start.merge(sp),
                });
            } else if self.cur().kind == TokenKind::KwSelfLower {
                let sp = self.bump().span;
                params.push(Param {
                    name: "self".to_string(),
                    ty: TypeExpr {
                        kind: TypeKind::Named {
                            name: "Self".to_string(),
                            args: Vec::new(),
                        },
                        span: sp,
                    },
                    is_mut: false,
                    self_kind: SelfKind::Value,
                    span: sp,
                });
            } else {
                let is_mut = self.eat(&TokenKind::KwMut) || self.eat(&TokenKind::KwVar);
                let (name, _) = self.expect_ident("parameter name");
                self.expect(&TokenKind::Colon, "`:`");
                let ty = self.parse_type();
                let end = ty.span;
                params.push(Param {
                    name,
                    ty,
                    is_mut,
                    self_kind: SelfKind::None,
                    span: p_start.merge(end),
                });
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        params
    }

    fn parse_type_args(&mut self) -> Vec<TypeExpr> {
        self.expect(&TokenKind::LBrack, "`[`");
        let mut args = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrack | TokenKind::Eof) {
            args.push(self.parse_type());
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrack, "`]`");
        args
    }

    fn parse_type(&mut self) -> TypeExpr {
        let start = self.cur_span();
        match self.cur().kind.clone() {
            TokenKind::Bang => {
                let sp = self.bump().span;
                TypeExpr {
                    kind: TypeKind::Never,
                    span: sp,
                }
            }
            TokenKind::Amp => {
                self.bump();
                let is_mut = self.eat(&TokenKind::KwMut);
                if self.eat(&TokenKind::LBrack) {
                    let elem = self.parse_type();
                    let end = self.expect(&TokenKind::RBrack, "`]`");
                    TypeExpr {
                        kind: TypeKind::Slice {
                            is_mut,
                            inner: Box::new(elem),
                        },
                        span: start.merge(end),
                    }
                } else {
                    let inner = self.parse_type();
                    let end = inner.span;
                    TypeExpr {
                        kind: TypeKind::Ref {
                            is_mut,
                            inner: Box::new(inner),
                        },
                        span: start.merge(end),
                    }
                }
            }
            TokenKind::LBrack => {
                self.bump();
                let elem = self.parse_type();
                if self.eat(&TokenKind::Semi) {
                    let len = match self.cur().kind {
                        TokenKind::Int(v) if v >= 0 => {
                            self.bump();
                            v as usize
                        }
                        _ => {
                            self.diags.push(
                                Diagnostic::error("E0104", "expected non-negative array length")
                                    .with_label(self.cur_span(), "expected integer"),
                            );
                            0
                        }
                    };
                    let end = self.expect(&TokenKind::RBrack, "`]`");
                    TypeExpr {
                        kind: TypeKind::Array {
                            elem: Box::new(elem),
                            len,
                        },
                        span: start.merge(end),
                    }
                } else {
                    let end = self.expect(&TokenKind::RBrack, "`]`");
                    TypeExpr {
                        kind: TypeKind::Slice {
                            is_mut: false,
                            inner: Box::new(elem),
                        },
                        span: start.merge(end),
                    }
                }
            }
            TokenKind::LParen => {
                self.bump();
                if self.eat(&TokenKind::RParen) {
                    return TypeExpr {
                        kind: TypeKind::Unit,
                        span: start.merge(self.cur_span()),
                    };
                }
                let mut elems = Vec::new();
                while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                    elems.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.expect(&TokenKind::RParen, "`)`");
                if elems.len() == 1 {
                    elems.into_iter().next().unwrap()
                } else {
                    TypeExpr {
                        kind: TypeKind::Tuple(elems),
                        span: start.merge(end),
                    }
                }
            }
            TokenKind::LBrace => {
                // Refinement type: `{ x: i64 | x > 0 }`
                self.bump();
                let (var, _) = self.expect_ident("refinement variable");
                self.expect(&TokenKind::Colon, "`:`");
                let base = self.parse_type();
                self.expect(&TokenKind::Pipe, "`|`");
                let prev = self.no_struct_lit;
                self.no_struct_lit = false;
                let pred = self.parse_expr();
                self.no_struct_lit = prev;
                let end = self.expect(&TokenKind::RBrace, "`}`");
                TypeExpr {
                    kind: TypeKind::Refined {
                        var,
                        base: Box::new(base),
                        pred: Box::new(pred),
                    },
                    span: start.merge(end),
                }
            }
            TokenKind::KwFn => {
                self.bump();
                self.expect(&TokenKind::LParen, "`(`");
                let mut params = Vec::new();
                while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                    params.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
                let ret = if self.eat(&TokenKind::Arrow) {
                    self.parse_type()
                } else {
                    TypeExpr {
                        kind: TypeKind::Unit,
                        span: self.cur_span(),
                    }
                };
                let mut effects = Vec::new();
                if self.eat(&TokenKind::KwWith) {
                    loop {
                        let (ename, esp) = self.expect_ident("effect name");
                        effects.push(EffectRef {
                            name: ename,
                            args: Vec::new(),
                            span: esp,
                        });
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                }
                let end = ret.span;
                TypeExpr {
                    kind: TypeKind::Fn {
                        params,
                        ret: Box::new(ret),
                        effects,
                    },
                    span: start.merge(end),
                }
            }
            TokenKind::KwDyn => {
                self.bump();
                let (tname, end) = self.expect_ident("trait name");
                TypeExpr {
                    kind: TypeKind::DynTrait(tname),
                    span: start.merge(end),
                }
            }
            TokenKind::Ident(s) => {
                let sp = self.bump().span;
                if s == "_" {
                    return TypeExpr {
                        kind: TypeKind::Infer,
                        span: sp,
                    };
                }
                let args = if self.cur().kind == TokenKind::LBrack {
                    self.parse_type_args()
                } else {
                    Vec::new()
                };
                let end = self.cur_span();
                TypeExpr {
                    kind: TypeKind::Named { name: s, args },
                    span: start.merge(end),
                }
            }
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0105", format!("expected type, found `{:?}`", self.cur().kind))
                        .with_label(sp, "expected a type"),
                );
                TypeExpr {
                    kind: TypeKind::Infer,
                    span: sp,
                }
            }
        }
    }

    fn parse_block(&mut self) -> Block {
        let start = self.expect(&TokenKind::LBrace, "`{`");
        let mut stmts = Vec::new();
        let mut tail = None;

        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            if self.eat(&TokenKind::Semi) {
                continue;
            }
            match self.cur().kind {
                TokenKind::KwLet | TokenKind::KwVar => {
                    let s_start = self.cur_span();
                    let is_var = self.bump().kind == TokenKind::KwVar;
                    let is_mut = is_var || self.eat(&TokenKind::KwMut);
                    let pat = self.parse_pattern();
                    let ty = if self.eat(&TokenKind::Colon) {
                        Some(self.parse_type())
                    } else {
                        None
                    };
                    self.expect(&TokenKind::Eq, "`=`");
                    let init = self.parse_expr();
                    let sp = s_start.merge(init.span);
                    self.eat(&TokenKind::Semi);
                    stmts.push(Stmt {
                        kind: StmtKind::Let { pat, is_mut, ty, init },
                        span: sp,
                    });
                }
                TokenKind::KwAssert => {
                    let s_start = self.bump().span;
                    let cond = self.parse_expr();
                    let msg = if self.eat(&TokenKind::Comma) {
                        Some(self.parse_expr())
                    } else {
                        None
                    };
                    let sp = s_start.merge(cond.span);
                    self.eat(&TokenKind::Semi);
                    stmts.push(Stmt {
                        kind: StmtKind::Assert { cond, msg },
                        span: sp,
                    });
                }
                TokenKind::KwConst | TokenKind::KwStruct | TokenKind::KwEnum | TokenKind::KwFn => {
                    if let Some(it) = self.parse_item() {
                        let sp = it.span;
                        stmts.push(Stmt {
                            kind: StmtKind::Item(Box::new(it)),
                            span: sp,
                        });
                    }
                }
                _ => {
                    let expr = self.parse_expr();
                    let has_semi = self.eat(&TokenKind::Semi);
                    if !has_semi && self.cur().kind == TokenKind::RBrace {
                        tail = Some(Box::new(expr));
                        break;
                    } else {
                        let sp = expr.span;
                        stmts.push(Stmt {
                            kind: StmtKind::Expr(expr),
                            span: sp,
                        });
                    }
                }
            }
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        Block {
            stmts,
            tail,
            span: start.merge(end),
        }
    }

    fn parse_pattern(&mut self) -> Pattern {
        let first = self.parse_single_pattern();
        if self.cur().kind == TokenKind::Pipe {
            let start = first.span;
            let mut alts = vec![first];
            while self.eat(&TokenKind::Pipe) {
                alts.push(self.parse_single_pattern());
            }
            let end = alts.last().unwrap().span;
            Pattern {
                kind: PatternKind::Or(alts),
                span: start.merge(end),
            }
        } else {
            first
        }
    }

    fn parse_single_pattern(&mut self) -> Pattern {
        let start = self.cur_span();
        match self.cur().kind.clone() {
            TokenKind::Minus => {
                self.bump();
                if let TokenKind::Int(v) = self.cur().kind {
                    let sp = self.bump().span;
                    let lo = -v;
                    if self.eat(&TokenKind::DotDotEq) || self.eat(&TokenKind::DotDot) {
                        let incl = self.tokens[self.pos - 1].kind == TokenKind::DotDotEq;
                        let hi = self.parse_signed_int();
                        return Pattern {
                            kind: PatternKind::Range { lo, hi, inclusive: incl },
                            span: start.merge(self.cur_span()),
                        };
                    }
                    Pattern {
                        kind: PatternKind::Int(lo),
                        span: start.merge(sp),
                    }
                } else {
                    Pattern {
                        kind: PatternKind::Wildcard,
                        span: start,
                    }
                }
            }
            TokenKind::Int(v) => {
                let sp = self.bump().span;
                if self.eat(&TokenKind::DotDotEq) {
                    let hi = self.parse_signed_int();
                    return Pattern {
                        kind: PatternKind::Range {
                            lo: v,
                            hi,
                            inclusive: true,
                        },
                        span: start.merge(self.cur_span()),
                    };
                }
                if self.eat(&TokenKind::DotDot) {
                    let hi = self.parse_signed_int();
                    return Pattern {
                        kind: PatternKind::Range {
                            lo: v,
                            hi,
                            inclusive: false,
                        },
                        span: start.merge(self.cur_span()),
                    };
                }
                Pattern {
                    kind: PatternKind::Int(v),
                    span: sp,
                }
            }
            TokenKind::KwTrue => {
                let sp = self.bump().span;
                Pattern {
                    kind: PatternKind::Bool(true),
                    span: sp,
                }
            }
            TokenKind::KwFalse => {
                let sp = self.bump().span;
                Pattern {
                    kind: PatternKind::Bool(false),
                    span: sp,
                }
            }
            TokenKind::Char(c) => {
                let sp = self.bump().span;
                Pattern {
                    kind: PatternKind::Char(c),
                    span: sp,
                }
            }
            TokenKind::Str(s) => {
                let sp = self.bump().span;
                Pattern {
                    kind: PatternKind::Str(s),
                    span: sp,
                }
            }
            TokenKind::LParen => {
                self.bump();
                let mut pats = Vec::new();
                while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                    pats.push(self.parse_pattern());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.expect(&TokenKind::RParen, "`)`");
                Pattern {
                    kind: PatternKind::Tuple(pats),
                    span: start.merge(end),
                }
            }
            TokenKind::KwMut => {
                self.bump();
                let (name, sp) = self.expect_ident("pattern binding");
                Pattern {
                    kind: PatternKind::Ident { name, is_mut: true },
                    span: start.merge(sp),
                }
            }
            TokenKind::Ident(s) => {
                let sp = self.bump().span;
                if s == "_" {
                    return Pattern {
                        kind: PatternKind::Wildcard,
                        span: sp,
                    };
                }
                if self.eat(&TokenKind::ColonColon) {
                    let (vname, _) = self.expect_ident("variant name");
                    let fields = self.parse_variant_pat_fields();
                    return Pattern {
                        kind: PatternKind::Variant {
                            enum_name: Some(s),
                            variant: vname,
                            fields,
                        },
                        span: start.merge(self.cur_span()),
                    };
                }
                if self.cur().kind == TokenKind::LParen {
                    let fields = self.parse_variant_pat_fields();
                    return Pattern {
                        kind: PatternKind::Variant {
                            enum_name: None,
                            variant: s,
                            fields,
                        },
                        span: start.merge(self.cur_span()),
                    };
                }
                if self.cur().kind == TokenKind::LBrace {
                    self.bump();
                    let mut fields = Vec::new();
                    let mut rest = false;
                    while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
                        if self.eat(&TokenKind::DotDot) {
                            rest = true;
                            break;
                        }
                        let (fnm, fsp) = self.expect_ident("field name");
                        let pat = if self.eat(&TokenKind::Colon) {
                            self.parse_pattern()
                        } else {
                            Pattern {
                                kind: PatternKind::Ident {
                                    name: fnm.clone(),
                                    is_mut: false,
                                },
                                span: fsp,
                            }
                        };
                        fields.push((fnm, pat));
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    let end = self.expect(&TokenKind::RBrace, "`}`");
                    return Pattern {
                        kind: PatternKind::Struct { name: s, fields, rest },
                        span: start.merge(end),
                    };
                }
                // Bare PascalCase identifier in match patterns could be a unit variant
                Pattern {
                    kind: PatternKind::Ident {
                        name: s,
                        is_mut: false,
                    },
                    span: sp,
                }
            }
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0106", format!("expected pattern, found `{:?}`", self.cur().kind))
                        .with_label(sp, "expected pattern"),
                );
                Pattern {
                    kind: PatternKind::Wildcard,
                    span: sp,
                }
            }
        }
    }

    fn parse_signed_int(&mut self) -> i64 {
        let neg = self.eat(&TokenKind::Minus);
        let v = match self.cur().kind {
            TokenKind::Int(n) => {
                self.bump();
                n
            }
            _ => 0,
        };
        if neg { -v } else { v }
    }

    fn parse_variant_pat_fields(&mut self) -> VariantPatternFields {
        if self.eat(&TokenKind::LParen) {
            let mut pats = Vec::new();
            while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                pats.push(self.parse_pattern());
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
            VariantPatternFields::Tuple(pats)
        } else if self.eat(&TokenKind::LBrace) {
            let mut fields = Vec::new();
            while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
                let (fnm, fsp) = self.expect_ident("field name");
                let pat = if self.eat(&TokenKind::Colon) {
                    self.parse_pattern()
                } else {
                    Pattern {
                        kind: PatternKind::Ident {
                            name: fnm.clone(),
                            is_mut: false,
                        },
                        span: fsp,
                    }
                };
                fields.push((fnm, pat));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RBrace, "`}`");
            VariantPatternFields::Struct(fields)
        } else {
            VariantPatternFields::Unit
        }
    }

    fn parse_expr(&mut self) -> Expr {
        self.parse_bin(1)
    }

    fn bin_prec(k: &TokenKind) -> Option<(u8, bool, Option<BinOp>)> {
        // (precedence, right_assoc, op; None for PipeGt handled specially)
        match k {
            TokenKind::Eq => Some((1, true, Some(BinOp::Assign))),
            TokenKind::PlusEq => Some((1, true, Some(BinOp::AddAssign))),
            TokenKind::MinusEq => Some((1, true, Some(BinOp::SubAssign))),
            TokenKind::StarEq => Some((1, true, Some(BinOp::MulAssign))),
            TokenKind::SlashEq => Some((1, true, Some(BinOp::DivAssign))),
            TokenKind::PercentEq => Some((1, true, Some(BinOp::RemAssign))),
            TokenKind::AmpEq => Some((1, true, Some(BinOp::BitAndAssign))),
            TokenKind::PipeEq => Some((1, true, Some(BinOp::BitOrAssign))),
            TokenKind::CaretEq => Some((1, true, Some(BinOp::BitXorAssign))),
            TokenKind::ShlEq => Some((1, true, Some(BinOp::ShlAssign))),
            TokenKind::ShrEq => Some((1, true, Some(BinOp::ShrAssign))),
            TokenKind::PipeGt => Some((2, false, None)),
            TokenKind::OrOr => Some((3, false, Some(BinOp::Or))),
            TokenKind::AndAnd => Some((4, false, Some(BinOp::And))),
            TokenKind::EqEq => Some((5, false, Some(BinOp::Eq))),
            TokenKind::Ne => Some((5, false, Some(BinOp::Ne))),
            TokenKind::Lt => Some((6, false, Some(BinOp::Lt))),
            TokenKind::Le => Some((6, false, Some(BinOp::Le))),
            TokenKind::Gt => Some((6, false, Some(BinOp::Gt))),
            TokenKind::Ge => Some((6, false, Some(BinOp::Ge))),
            TokenKind::Pipe => Some((7, false, Some(BinOp::BitOr))),
            TokenKind::Caret => Some((8, false, Some(BinOp::BitXor))),
            TokenKind::Amp => Some((9, false, Some(BinOp::BitAnd))),
            TokenKind::Shl => Some((10, false, Some(BinOp::Shl))),
            TokenKind::Shr => Some((10, false, Some(BinOp::Shr))),
            TokenKind::Plus => Some((11, false, Some(BinOp::Add))),
            TokenKind::Minus => Some((11, false, Some(BinOp::Sub))),
            TokenKind::Star => Some((12, false, Some(BinOp::Mul))),
            TokenKind::Slash => Some((12, false, Some(BinOp::Div))),
            TokenKind::Percent => Some((12, false, Some(BinOp::Rem))),
            _ => None,
        }
    }

    fn parse_bin(&mut self, min_p: u8) -> Expr {
        let mut lhs = self.parse_unary();
        loop {
            // `as Type` cast has high precedence (13)
            if min_p <= 13 && self.eat(&TokenKind::KwAs) {
                let ty = self.parse_type();
                let sp = lhs.span.merge(ty.span);
                lhs = Expr {
                    kind: ExprKind::Cast {
                        expr: Box::new(lhs),
                        ty,
                    },
                    span: sp,
                };
                continue;
            }
            // A newline followed by `&`, `-`, or `*` starts a fresh unary statement/tail expression (e.g. `&local`, `-1`)!
            if self.cur().newline_before
                && matches!(self.cur().kind, TokenKind::Amp | TokenKind::Minus | TokenKind::Star)
            {
                break;
            }
            let Some((prec, right_assoc, maybe_op)) = Self::bin_prec(&self.cur().kind) else {
                break;
            };
            if prec < min_p {
                break;
            }
            self.bump();
            let next_min = if right_assoc { prec } else { prec + 1 };
            let rhs = self.parse_bin(next_min);
            let sp = lhs.span.merge(rhs.span);
            if let Some(op) = maybe_op {
                lhs = Expr {
                    kind: ExprKind::Binary {
                        op,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                    span: sp,
                };
            } else {
                // Pipe operator: `a |> f(b)` => `f(a, b)`, `a |> f` => `f(a)`
                lhs = match rhs.kind {
                    ExprKind::Call {
                        callee,
                        type_args,
                        mut args,
                    } => {
                        args.insert(0, lhs);
                        Expr {
                            kind: ExprKind::Call {
                                callee,
                                type_args,
                                args,
                            },
                            span: sp,
                        }
                    }
                    _ => Expr {
                        kind: ExprKind::Call {
                            callee: Box::new(rhs),
                            type_args: Vec::new(),
                            args: vec![lhs],
                        },
                        span: sp,
                    },
                };
            }
        }
        lhs
    }

    fn parse_unary(&mut self) -> Expr {
        let start = self.cur_span();
        match self.cur().kind {
            TokenKind::Minus => {
                self.bump();
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                if let ExprKind::Int(v) = inner.kind {
                    return Expr {
                        kind: ExprKind::Int(v.wrapping_neg()),
                        span: sp,
                    };
                }
                if let ExprKind::Float(v) = inner.kind {
                    return Expr {
                        kind: ExprKind::Float(-v),
                        span: sp,
                    };
                }
                Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(inner),
                    },
                    span: sp,
                }
            }
            TokenKind::Bang => {
                self.bump();
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(inner),
                    },
                    span: sp,
                }
            }
            TokenKind::Tilde => {
                self.bump();
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::BitNot,
                        expr: Box::new(inner),
                    },
                    span: sp,
                }
            }
            TokenKind::Amp => {
                self.bump();
                let is_mut = self.eat(&TokenKind::KwMut);
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                Expr {
                    kind: ExprKind::Unary {
                        op: if is_mut { UnaryOp::MutRef } else { UnaryOp::Ref },
                        expr: Box::new(inner),
                    },
                    span: sp,
                }
            }
            TokenKind::Star => {
                self.bump();
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Deref,
                        expr: Box::new(inner),
                    },
                    span: sp,
                }
            }
            TokenKind::KwTake => {
                self.bump();
                let inner = self.parse_unary();
                let sp = start.merge(inner.span);
                Expr {
                    kind: ExprKind::Take(Box::new(inner)),
                    span: sp,
                }
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Expr {
        let mut expr = self.parse_primary();
        loop {
            // A newline followed by `(` or `[` starts a fresh statement/tail expression, NOT a call/index on the previous line!
            if self.cur().newline_before
                && matches!(self.cur().kind, TokenKind::LParen | TokenKind::LBrack)
            {
                break;
            }
            match self.cur().kind {
                TokenKind::LParen => {
                    let args = self.parse_call_args();
                    let sp = expr.span.merge(self.cur_span());
                    expr = Expr {
                        kind: ExprKind::Call {
                            callee: Box::new(expr),
                            type_args: Vec::new(),
                            args,
                        },
                        span: sp,
                    };
                }
                TokenKind::Dot => {
                    self.bump();
                    if let TokenKind::Int(idx) = self.cur().kind {
                        let sp = self.bump().span;
                        let span = expr.span.merge(sp);
                        expr = Expr {
                            kind: ExprKind::TupleIndex {
                                receiver: Box::new(expr),
                                index: idx as usize,
                            },
                            span,
                        };
                    } else {
                        let (member, msp) = self.expect_ident("field or method name");
                        let type_args = if self.cur().kind == TokenKind::LBrack
                            && self.looks_like_type_args_before_paren()
                        {
                            self.parse_type_args()
                        } else {
                            Vec::new()
                        };
                        if self.cur().kind == TokenKind::LParen {
                            let args = self.parse_call_args();
                            let sp = expr.span.merge(self.cur_span());
                            expr = Expr {
                                kind: ExprKind::MethodCall {
                                    receiver: Box::new(expr),
                                    method: member,
                                    type_args,
                                    args,
                                },
                                span: sp,
                            };
                        } else {
                            let sp = expr.span.merge(msp);
                            expr = Expr {
                                kind: ExprKind::Field {
                                    receiver: Box::new(expr),
                                    field: member,
                                },
                                span: sp,
                            };
                        }
                    }
                }
                TokenKind::LBrack => {
                    // Could be generic call `f[T](args)` or indexing `a[i]` or slice `a[lo..hi]`
                    if let ExprKind::Ident(ref nm) = expr.kind {
                        if nm.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                            && self.looks_like_type_args_before_paren()
                        {
                            let type_args = self.parse_type_args();
                            if self.cur().kind == TokenKind::LParen {
                                let args = self.parse_call_args();
                                let sp = expr.span.merge(self.cur_span());
                                expr = Expr {
                                    kind: ExprKind::Call {
                                        callee: Box::new(expr),
                                        type_args,
                                        args,
                                    },
                                    span: sp,
                                };
                                continue;
                            } else if self.cur().kind == TokenKind::ColonColon {
                                self.bump();
                                let (seg, seg_sp) = self.expect_ident("variant or associated item");
                                let sp = expr.span.merge(seg_sp);
                                let segs = vec![nm.clone(), seg];
                                expr = Expr {
                                    kind: ExprKind::Path {
                                        segments: segs,
                                        type_args,
                                    },
                                    span: sp,
                                };
                                continue;
                            } else if !self.no_struct_lit && self.cur().kind == TokenKind::LBrace {
                                let name = nm.clone();
                                expr = self.parse_struct_lit(name, type_args, expr.span);
                                continue;
                            }
                        }
                    } else if matches!(expr.kind, ExprKind::Path { .. })
                        && self.looks_like_type_args_before_paren()
                    {
                        let type_args = self.parse_type_args();
                        if self.cur().kind == TokenKind::LParen {
                            let args = self.parse_call_args();
                            let sp = expr.span.merge(self.cur_span());
                            expr = Expr {
                                kind: ExprKind::Call {
                                    callee: Box::new(expr),
                                    type_args,
                                    args,
                                },
                                span: sp,
                            };
                            continue;
                        }
                    }
                    self.bump(); // `[`
                    if self.eat(&TokenKind::DotDot) {
                        let hi = if self.cur().kind == TokenKind::RBrack {
                            None
                        } else {
                            Some(Box::new(self.parse_expr()))
                        };
                        let end = self.expect(&TokenKind::RBrack, "`]`");
                        let sp = expr.span.merge(end);
                        expr = Expr {
                            kind: ExprKind::Slice {
                                receiver: Box::new(expr),
                                lo: None,
                                hi,
                            },
                            span: sp,
                        };
                    } else {
                        let first = self.parse_expr();
                        if self.eat(&TokenKind::DotDot) {
                            let hi = if self.cur().kind == TokenKind::RBrack {
                                None
                            } else {
                                Some(Box::new(self.parse_expr()))
                            };
                            let end = self.expect(&TokenKind::RBrack, "`]`");
                            let sp = expr.span.merge(end);
                            expr = Expr {
                                kind: ExprKind::Slice {
                                    receiver: Box::new(expr),
                                    lo: Some(Box::new(first)),
                                    hi,
                                },
                                span: sp,
                            };
                        } else {
                            let end = self.expect(&TokenKind::RBrack, "`]`");
                            let sp = expr.span.merge(end);
                            expr = Expr {
                                kind: ExprKind::Index {
                                    receiver: Box::new(expr),
                                    index: Box::new(first),
                                },
                                span: sp,
                            };
                        }
                    }
                }
                TokenKind::Question => {
                    let sp = self.bump().span;
                    let span = expr.span.merge(sp);
                    expr = Expr {
                        kind: ExprKind::Try(Box::new(expr)),
                        span,
                    };
                }
                _ => break,
            }
        }
        expr
    }

    /// Look ahead past matching `[...]` to see if followed by `(`, `::`, or `{` (struct/generic instantiation)
    fn looks_like_type_args_before_paren(&self) -> bool {
        if self.cur().kind != TokenKind::LBrack {
            return false;
        }
        let mut depth = 0usize;
        let mut off = 0usize;
        loop {
            let tk = &self.peek(off).kind;
            match tk {
                TokenKind::LBrack => depth += 1,
                TokenKind::RBrack => {
                    depth -= 1;
                    if depth == 0 {
                        let after = &self.peek(off + 1).kind;
                        if matches!(after, TokenKind::LBrace) && self.no_struct_lit {
                            return false;
                        }
                        return matches!(
                            after,
                            TokenKind::LParen | TokenKind::ColonColon | TokenKind::LBrace | TokenKind::Dot
                        );
                    }
                }
                TokenKind::Eof | TokenKind::Semi => return false,
                _ => {}
            }
            off += 1;
            if off > 64 {
                return false;
            }
        }
    }

    fn parse_call_args(&mut self) -> Vec<Expr> {
        self.expect(&TokenKind::LParen, "`(`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = false;
        let mut args = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
            args.push(self.parse_expr());
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.no_struct_lit = prev;
        self.expect(&TokenKind::RParen, "`)`");
        args
    }

    fn parse_struct_lit(&mut self, name: String, type_args: Vec<TypeExpr>, start: Span) -> Expr {
        self.expect(&TokenKind::LBrace, "`{`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = false;
        let mut fields = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let (fnm, fsp) = self.expect_ident("field name");
            let val = if self.eat(&TokenKind::Colon) {
                self.parse_expr()
            } else {
                Expr {
                    kind: ExprKind::Ident(fnm.clone()),
                    span: fsp,
                }
            };
            fields.push((fnm, val));
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.no_struct_lit = prev;
        let end = self.expect(&TokenKind::RBrace, "`}`");
        Expr {
            kind: ExprKind::StructLit {
                name,
                type_args,
                fields,
            },
            span: start.merge(end),
        }
    }

    fn parse_primary(&mut self) -> Expr {
        let start = self.cur_span();
        match self.cur().kind.clone() {
            TokenKind::Int(v) => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Int(v),
                    span: sp,
                }
            }
            TokenKind::Float(v) => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Float(v),
                    span: sp,
                }
            }
            TokenKind::KwTrue => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Bool(true),
                    span: sp,
                }
            }
            TokenKind::KwFalse => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Bool(false),
                    span: sp,
                }
            }
            TokenKind::Char(c) => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Char(c),
                    span: sp,
                }
            }
            TokenKind::Str(s) => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Str(s),
                    span: sp,
                }
            }
            TokenKind::FStr(s) => {
                let sp = self.bump().span;
                self.desugar_fstring(&s, sp)
            }
            TokenKind::KwSelfLower => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Ident("self".to_string()),
                    span: sp,
                }
            }
            TokenKind::Ident(s) => {
                let sp = self.bump().span;
                if self.cur().kind == TokenKind::ColonColon {
                    let mut segments = vec![s];
                    while self.eat(&TokenKind::ColonColon) {
                        let (seg, _) = self.expect_ident("path segment");
                        segments.push(seg);
                    }
                    if !self.no_struct_lit && self.cur().kind == TokenKind::LBrace {
                        let full = segments.join("::");
                        return self.parse_struct_lit(full, Vec::new(), sp);
                    }
                    let end = self.cur_span();
                    return Expr {
                        kind: ExprKind::Path {
                            segments,
                            type_args: Vec::new(),
                        },
                        span: sp.merge(end),
                    };
                }
                if !self.no_struct_lit
                    && self.cur().kind == TokenKind::LBrace
                    && s.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                {
                    return self.parse_struct_lit(s, Vec::new(), sp);
                }
                Expr {
                    kind: ExprKind::Ident(s),
                    span: sp,
                }
            }
            TokenKind::LParen => {
                self.bump();
                if self.eat(&TokenKind::RParen) {
                    return Expr {
                        kind: ExprKind::Unit,
                        span: start.merge(self.cur_span()),
                    };
                }
                let prev = self.no_struct_lit;
                self.no_struct_lit = false;
                let first = self.parse_expr();
                if self.eat(&TokenKind::Comma) {
                    let mut elems = vec![first];
                    while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                        elems.push(self.parse_expr());
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.no_struct_lit = prev;
                    let end = self.expect(&TokenKind::RParen, "`)`");
                    Expr {
                        kind: ExprKind::Tuple(elems),
                        span: start.merge(end),
                    }
                } else {
                    self.no_struct_lit = prev;
                    self.expect(&TokenKind::RParen, "`)`");
                    first
                }
            }
            TokenKind::LBrack => {
                self.bump();
                let prev = self.no_struct_lit;
                self.no_struct_lit = false;
                if self.eat(&TokenKind::RBrack) {
                    self.no_struct_lit = prev;
                    return Expr {
                        kind: ExprKind::Array(Vec::new()),
                        span: start.merge(self.cur_span()),
                    };
                }
                let first = self.parse_expr();
                if self.eat(&TokenKind::Semi) {
                    let count = match self.cur().kind {
                        TokenKind::Int(v) if v >= 0 => {
                            self.bump();
                            v as usize
                        }
                        _ => 0,
                    };
                    self.no_struct_lit = prev;
                    let end = self.expect(&TokenKind::RBrack, "`]`");
                    Expr {
                        kind: ExprKind::ArrayRepeat {
                            val: Box::new(first),
                            count,
                        },
                        span: start.merge(end),
                    }
                } else {
                    let mut elems = vec![first];
                    while self.eat(&TokenKind::Comma) {
                        if self.cur().kind == TokenKind::RBrack {
                            break;
                        }
                        elems.push(self.parse_expr());
                    }
                    self.no_struct_lit = prev;
                    let end = self.expect(&TokenKind::RBrack, "`]`");
                    Expr {
                        kind: ExprKind::Array(elems),
                        span: start.merge(end),
                    }
                }
            }
            TokenKind::LBrace => {
                let blk = self.parse_block();
                let sp = blk.span;
                Expr {
                    kind: ExprKind::Block(blk),
                    span: sp,
                }
            }
            TokenKind::KwIf => self.parse_if(),
            TokenKind::KwWhile => self.parse_while(),
            TokenKind::KwLoop => {
                self.bump();
                let body = self.parse_block();
                let sp = start.merge(body.span);
                Expr {
                    kind: ExprKind::Loop { body },
                    span: sp,
                }
            }
            TokenKind::KwFor => self.parse_for(),
            TokenKind::KwMatch => self.parse_match(),
            TokenKind::Pipe | TokenKind::OrOr => self.parse_closure(),
            TokenKind::KwReturn => {
                self.bump();
                let val = if matches!(
                    self.cur().kind,
                    TokenKind::Semi | TokenKind::RBrace | TokenKind::Eof | TokenKind::Comma
                ) {
                    None
                } else {
                    Some(Box::new(self.parse_expr()))
                };
                let sp = start.merge(self.cur_span());
                Expr {
                    kind: ExprKind::Return(val),
                    span: sp,
                }
            }
            TokenKind::KwBreak => {
                self.bump();
                let val = if matches!(
                    self.cur().kind,
                    TokenKind::Semi | TokenKind::RBrace | TokenKind::Eof | TokenKind::Comma
                ) {
                    None
                } else {
                    Some(Box::new(self.parse_expr()))
                };
                let sp = start.merge(self.cur_span());
                Expr {
                    kind: ExprKind::Break(val),
                    span: sp,
                }
            }
            TokenKind::KwContinue => {
                let sp = self.bump().span;
                Expr {
                    kind: ExprKind::Continue,
                    span: sp,
                }
            }
            TokenKind::KwBecome => {
                self.bump();
                let call = self.parse_expr();
                let sp = start.merge(call.span);
                Expr {
                    kind: ExprKind::Become(Box::new(call)),
                    span: sp,
                }
            }
            TokenKind::KwPerform => {
                self.bump();
                let (effect, _) = self.expect_ident("effect name");
                self.expect(&TokenKind::Dot, "`.`");
                let (op, _) = self.expect_ident("effect operation name");
                let args = self.parse_call_args();
                let sp = start.merge(self.cur_span());
                Expr {
                    kind: ExprKind::Perform { effect, op, args },
                    span: sp,
                }
            }
            TokenKind::KwHandle => self.parse_handle(),
            TokenKind::KwResume => {
                self.bump();
                self.expect(&TokenKind::LParen, "`(`");
                let val = if self.cur().kind == TokenKind::RParen {
                    Expr {
                        kind: ExprKind::Unit,
                        span: self.cur_span(),
                    }
                } else {
                    self.parse_expr()
                };
                let end = self.expect(&TokenKind::RParen, "`)`");
                Expr {
                    kind: ExprKind::Resume(Box::new(val)),
                    span: start.merge(end),
                }
            }
            TokenKind::KwSpawn => {
                self.bump();
                let body = self.parse_block();
                let sp = start.merge(body.span);
                Expr {
                    kind: ExprKind::Spawn(body),
                    span: sp,
                }
            }
            TokenKind::KwParallelFor => self.parse_parallel_for(),
            _ => {
                let sp = self.cur_span();
                self.diags.push(
                    Diagnostic::error("E0107", format!("expected expression, found `{:?}`", self.cur().kind))
                        .with_label(sp, "expected expression"),
                );
                self.bump();
                Expr {
                    kind: ExprKind::Unit,
                    span: sp,
                }
            }
        }
    }

    fn desugar_fstring(&mut self, template: &str, sp: Span) -> Expr {
        // Parse `f"hello {expr} world"` into chained `str.concat` + `to_str(expr)` calls.
        let mut parts: Vec<Expr> = Vec::new();
        let bytes = template.as_bytes();
        let mut i = 0usize;
        let mut lit = String::new();
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    lit.push('{');
                    i += 2;
                    continue;
                }
                if !lit.is_empty() {
                    parts.push(Expr {
                        kind: ExprKind::Str(std::mem::take(&mut lit)),
                        span: sp,
                    });
                }
                i += 1;
                let expr_start = i;
                let mut depth = 1usize;
                while i < bytes.len() && depth > 0 {
                    if bytes[i] == b'{' {
                        depth += 1;
                    } else if bytes[i] == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    i += 1;
                }
                let inner_src = &template[expr_start..i];
                if i < bytes.len() && bytes[i] == b'}' {
                    i += 1;
                }
                let mut sub_diags = DiagBag::new();
                let sub_toks = lex(self.file_id, inner_src, &mut sub_diags);
                let mut sub_p = Parser {
                    file_id: self.file_id,
                    tokens: sub_toks,
                    pos: 0,
                    diags: &mut sub_diags,
                    no_struct_lit: false,
                };
                let inner_expr = sub_p.parse_expr();
                self.diags.extend(sub_diags);
                parts.push(Expr {
                    kind: ExprKind::Call {
                        callee: Box::new(Expr {
                            kind: ExprKind::Ident("__fmt_to_str".to_string()),
                            span: sp,
                        }),
                        type_args: Vec::new(),
                        args: vec![inner_expr],
                    },
                    span: sp,
                });
            } else if bytes[i] == b'}' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                lit.push('}');
                i += 2;
            } else {
                let c = template[i..].chars().next().unwrap();
                lit.push(c);
                i += c.len_utf8();
            }
        }
        if !lit.is_empty() || parts.is_empty() {
            parts.push(Expr {
                kind: ExprKind::Str(lit),
                span: sp,
            });
        }
        let mut iter = parts.into_iter();
        let mut acc = iter.next().unwrap();
        for p in iter {
            acc = Expr {
                kind: ExprKind::MethodCall {
                    receiver: Box::new(Expr {
                        kind: ExprKind::Ident("str".to_string()),
                        span: sp,
                    }),
                    method: "concat".to_string(),
                    type_args: Vec::new(),
                    args: vec![acc, p],
                },
                span: sp,
            };
        }
        acc
    }

    fn parse_if(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwIf, "`if`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = true;
        let cond = self.parse_expr();
        self.no_struct_lit = prev;
        let then_br = self.parse_block();
        let else_br = if self.eat(&TokenKind::KwElse) {
            if self.cur().kind == TokenKind::KwIf {
                Some(Box::new(self.parse_if()))
            } else {
                let eb = self.parse_block();
                let sp = eb.span;
                Some(Box::new(Expr {
                    kind: ExprKind::Block(eb),
                    span: sp,
                }))
            }
        } else {
            None
        };
        let end = else_br.as_ref().map(|e| e.span).unwrap_or(then_br.span);
        Expr {
            kind: ExprKind::If {
                cond: Box::new(cond),
                then_br,
                else_br,
            },
            span: start.merge(end),
        }
    }

    fn parse_while(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwWhile, "`while`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = true;
        let cond = self.parse_expr();
        let invariant = if self.eat(&TokenKind::KwInvariant) {
            Some(Box::new(self.parse_expr()))
        } else {
            None
        };
        self.no_struct_lit = prev;
        let body = self.parse_block();
        let sp = start.merge(body.span);
        Expr {
            kind: ExprKind::While {
                cond: Box::new(cond),
                invariant,
                body,
            },
            span: sp,
        }
    }

    fn parse_for(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwFor, "`for`");
        let (var, _) = self.expect_ident("loop variable");
        self.expect(&TokenKind::KwIn, "`in`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = true;
        let lo = self.parse_expr();
        let inclusive = if self.eat(&TokenKind::DotDotEq) {
            true
        } else {
            self.expect(&TokenKind::DotDot, "`..` or `..=`");
            false
        };
        let hi = self.parse_expr();
        let invariant = if self.eat(&TokenKind::KwInvariant) {
            Some(Box::new(self.parse_expr()))
        } else {
            None
        };
        self.no_struct_lit = prev;
        let body = self.parse_block();
        let sp = start.merge(body.span);
        Expr {
            kind: ExprKind::For {
                var,
                start: Box::new(lo),
                end: Box::new(hi),
                inclusive,
                invariant,
                body,
            },
            span: sp,
        }
    }

    fn parse_parallel_for(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwParallelFor, "`parallel_for`");
        let (var, _) = self.expect_ident("loop variable");
        self.expect(&TokenKind::KwIn, "`in`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = true;
        let lo = self.parse_expr();
        self.expect(&TokenKind::DotDot, "`..`");
        let hi = self.parse_expr();
        self.no_struct_lit = prev;
        let body = self.parse_block();
        let sp = start.merge(body.span);
        Expr {
            kind: ExprKind::ParallelFor {
                start: Box::new(lo),
                end: Box::new(hi),
                var,
                body,
            },
            span: sp,
        }
    }

    fn parse_match(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwMatch, "`match`");
        let prev = self.no_struct_lit;
        self.no_struct_lit = true;
        let scrutinee = self.parse_expr();
        self.no_struct_lit = prev;
        self.expect(&TokenKind::LBrace, "`{`");
        let mut arms = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let pat = self.parse_pattern();
            let guard = if self.eat(&TokenKind::KwIf) {
                Some(self.parse_expr())
            } else {
                None
            };
            self.expect(&TokenKind::FatArrow, "`=>`");
            let body = self.parse_expr();
            let arm_sp = pat.span.merge(body.span);
            arms.push(MatchArm {
                pat,
                guard,
                body,
                span: arm_sp,
            });
            self.eat(&TokenKind::Comma);
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        Expr {
            kind: ExprKind::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            },
            span: start.merge(end),
        }
    }

    fn parse_handle(&mut self) -> Expr {
        let start = self.expect(&TokenKind::KwHandle, "`handle`");
        let body = self.parse_block();
        self.expect(&TokenKind::KwWith, "`with`");
        self.expect(&TokenKind::LBrace, "`{`");
        let mut arms = Vec::new();
        while !matches!(self.cur().kind, TokenKind::RBrace | TokenKind::Eof) {
            let arm_start = self.cur_span();
            let (effect, _) = self.expect_ident("effect name");
            self.expect(&TokenKind::Dot, "`.`");
            let (op, _) = self.expect_ident("operation name");
            self.expect(&TokenKind::LParen, "`(`");
            let mut params = Vec::new();
            while !matches!(self.cur().kind, TokenKind::RParen | TokenKind::Eof) {
                let (p, _) = self.expect_ident("handler param");
                params.push(p);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
            self.expect(&TokenKind::FatArrow, "`=>`");
            let arm_body = self.parse_expr();
            let arm_sp = arm_start.merge(arm_body.span);
            arms.push(HandlerArm {
                effect,
                op,
                params,
                body: arm_body,
                span: arm_sp,
            });
            self.eat(&TokenKind::Comma);
        }
        let end = self.expect(&TokenKind::RBrace, "`}`");
        Expr {
            kind: ExprKind::Handle { body, arms },
            span: start.merge(end),
        }
    }

    fn parse_closure(&mut self) -> Expr {
        let start = self.cur_span();
        let mut params = Vec::new();
        if self.eat(&TokenKind::OrOr) {
            // Zero-arg closure `|| body`
        } else {
            self.expect(&TokenKind::Pipe, "`|`");
            while !matches!(self.cur().kind, TokenKind::Pipe | TokenKind::Eof) {
                let (pname, _) = self.expect_ident("closure param");
                let ty = if self.eat(&TokenKind::Colon) {
                    Some(self.parse_type())
                } else {
                    None
                };
                params.push((pname, ty));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::Pipe, "`|`");
        }
        let ret = if self.eat(&TokenKind::Arrow) {
            Some(self.parse_type())
        } else {
            None
        };
        let body = self.parse_expr();
        let sp = start.merge(body.span);
        Expr {
            kind: ExprKind::Closure {
                params,
                ret,
                body: Box::new(body),
            },
            span: sp,
        }
    }
}
