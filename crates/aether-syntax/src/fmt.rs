use crate::ast::*;

/// Canonical AST pretty-printer powering `aether fmt`.
pub fn format_program(prog: &Program) -> String {
    let mut f = Formatter {
        out: String::new(),
        indent: 0,
    };
    for (i, item) in prog.items.iter().enumerate() {
        if i > 0 {
            f.out.push('\n');
        }
        f.fmt_item(item);
    }
    f.out
}

struct Formatter {
    out: String,
    indent: usize,
}

impl Formatter {
    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
    }

    fn fmt_item(&mut self, item: &Item) {
        self.pad();
        if item.is_pub && !matches!(item.kind, ItemKind::Fn(_)) {
            self.out.push_str("pub ");
        }
        match &item.kind {
            ItemKind::Use(u) => {
                self.out.push_str("use ");
                self.out.push_str(&u.path.join("."));
                if !u.items.is_empty() {
                    self.out.push_str(".{");
                    self.out.push_str(&u.items.join(", "));
                    self.out.push('}');
                }
                if let Some(a) = &u.alias {
                    self.out.push_str(" as ");
                    self.out.push_str(a);
                }
                self.out.push('\n');
            }
            ItemKind::Const(c) => {
                self.out.push_str("const ");
                self.out.push_str(&c.name);
                if let Some(t) = &c.ty {
                    self.out.push_str(": ");
                    self.fmt_type(t);
                }
                self.out.push_str(" = ");
                self.fmt_expr(&c.value);
                self.out.push('\n');
            }
            ItemKind::Static(s) => {
                self.out.push_str("static ");
                if s.is_mut {
                    self.out.push_str("mut ");
                }
                self.out.push_str(&s.name);
                self.out.push_str(": ");
                self.fmt_type(&s.ty);
                self.out.push_str(" = ");
                self.fmt_expr(&s.value);
                self.out.push('\n');
            }
            ItemKind::TypeAlias(t) => {
                self.out.push_str("type ");
                self.out.push_str(&t.name);
                self.fmt_generics(&t.generics);
                self.out.push_str(" = ");
                self.fmt_type(&t.ty);
                self.out.push('\n');
            }
            ItemKind::Effect(e) => {
                self.out.push_str("effect ");
                self.out.push_str(&e.name);
                self.fmt_generics(&e.generics);
                self.out.push_str(" {\n");
                self.indent += 1;
                for op in &e.ops {
                    self.pad();
                    self.out.push_str("fn ");
                    self.out.push_str(&op.name);
                    self.fmt_params(&op.params);
                    if !matches!(op.ret.kind, TypeKind::Unit) {
                        self.out.push_str(" -> ");
                        self.fmt_type(&op.ret);
                    }
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            ItemKind::Trait(tr) => {
                self.out.push_str("trait ");
                self.out.push_str(&tr.name);
                self.fmt_generics(&tr.generics);
                self.out.push_str(" {\n");
                self.indent += 1;
                for m in &tr.methods {
                    self.pad();
                    self.out.push_str("fn ");
                    self.out.push_str(&m.name);
                    self.fmt_params(&m.params);
                    if !matches!(m.ret.kind, TypeKind::Unit) {
                        self.out.push_str(" -> ");
                        self.fmt_type(&m.ret);
                    }
                    if let Some(b) = &m.default_body {
                        self.out.push(' ');
                        self.fmt_block(b);
                    }
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            ItemKind::Struct(st) => {
                self.out.push_str("struct ");
                self.out.push_str(&st.name);
                self.fmt_generics(&st.generics);
                self.out.push_str(" {\n");
                self.indent += 1;
                for f in &st.fields {
                    self.pad();
                    if f.is_pub {
                        self.out.push_str("pub ");
                    }
                    self.out.push_str(&f.name);
                    self.out.push_str(": ");
                    self.fmt_type(&f.ty);
                    self.out.push_str(",\n");
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            ItemKind::Enum(en) => {
                self.out.push_str("enum ");
                self.out.push_str(&en.name);
                self.fmt_generics(&en.generics);
                self.out.push_str(" {\n");
                self.indent += 1;
                for v in &en.variants {
                    self.pad();
                    self.out.push_str(&v.name);
                    match &v.kind {
                        VariantKind::Unit => {}
                        VariantKind::Tuple(ts) => {
                            self.out.push('(');
                            for (i, t) in ts.iter().enumerate() {
                                if i > 0 {
                                    self.out.push_str(", ");
                                }
                                self.fmt_type(t);
                            }
                            self.out.push(')');
                        }
                        VariantKind::Struct(fs) => {
                            self.out.push_str(" { ");
                            for (i, f) in fs.iter().enumerate() {
                                if i > 0 {
                                    self.out.push_str(", ");
                                }
                                self.out.push_str(&f.name);
                                self.out.push_str(": ");
                                self.fmt_type(&f.ty);
                            }
                            self.out.push_str(" }");
                        }
                    }
                    self.out.push_str(",\n");
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            ItemKind::Impl(im) => {
                self.out.push_str("impl");
                self.fmt_generics(&im.generics);
                self.out.push(' ');
                if let Some(tr) = &im.trait_name {
                    self.out.push_str(tr);
                    self.out.push_str(" for ");
                }
                self.out.push_str(&im.target_name);
                if !im.target_args.is_empty() {
                    self.out.push('[');
                    for (i, t) in im.target_args.iter().enumerate() {
                        if i > 0 {
                            self.out.push_str(", ");
                        }
                        self.fmt_type(t);
                    }
                    self.out.push(']');
                }
                self.out.push_str(" {\n");
                self.indent += 1;
                for (i, m) in im.methods.iter().enumerate() {
                    if i > 0 {
                        self.out.push('\n');
                    }
                    self.pad();
                    self.fmt_fn(m);
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            ItemKind::Fn(f) => self.fmt_fn(f),
            ItemKind::ExternFn(e) => {
                self.out.push_str(&format!("extern \"{}\" fn {}", e.abi, e.name));
                self.fmt_params(&e.params);
                if !matches!(e.ret.kind, TypeKind::Unit) {
                    self.out.push_str(" -> ");
                    self.fmt_type(&e.ret);
                }
                self.out.push('\n');
            }
            ItemKind::Test(t) => {
                self.out.push_str(&format!("test \"{}\" ", t.name));
                self.fmt_block(&t.body);
                self.out.push('\n');
            }
        }
    }

    fn fmt_fn(&mut self, f: &FnDecl) {
        if f.is_pub {
            self.out.push_str("pub ");
        }
        self.out.push_str("fn ");
        self.out.push_str(&f.name);
        self.fmt_generics(&f.generics);
        self.fmt_params(&f.params);
        if !matches!(f.ret.kind, TypeKind::Unit) {
            self.out.push_str(" -> ");
            self.fmt_type(&f.ret);
        }
        if f.is_pure || !f.effects.is_empty() {
            self.out.push_str(" with ");
            let mut first = true;
            if f.is_pure {
                self.out.push_str("pure");
                first = false;
            }
            for e in &f.effects {
                if !first {
                    self.out.push_str(", ");
                }
                first = false;
                self.out.push_str(&e.name);
            }
        }
        if !f.requires.is_empty() {
            self.out.push_str(" requires ");
            for (i, r) in f.requires.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.fmt_expr(r);
            }
        }
        if !f.ensures.is_empty() {
            self.out.push_str(" ensures ");
            for (i, e) in f.ensures.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.fmt_expr(e);
            }
        }
        self.out.push(' ');
        self.fmt_block(&f.body);
        self.out.push('\n');
    }

    fn fmt_generics(&mut self, gs: &[GenericParam]) {
        if gs.is_empty() {
            return;
        }
        self.out.push('[');
        for (i, g) in gs.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&g.name);
            if !g.bounds.is_empty() {
                self.out.push_str(": ");
                self.out.push_str(&g.bounds.join(" + "));
            }
        }
        self.out.push(']');
    }

    fn fmt_params(&mut self, ps: &[Param]) {
        self.out.push('(');
        for (i, p) in ps.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            match p.self_kind {
                SelfKind::Value => self.out.push_str("self"),
                SelfKind::Ref => self.out.push_str("&self"),
                SelfKind::MutRef => self.out.push_str("&mut self"),
                SelfKind::None => {
                    if p.is_mut {
                        self.out.push_str("mut ");
                    }
                    self.out.push_str(&p.name);
                    self.out.push_str(": ");
                    self.fmt_type(&p.ty);
                }
            }
        }
        self.out.push(')');
    }

    fn fmt_type(&mut self, t: &TypeExpr) {
        match &t.kind {
            TypeKind::Unit => self.out.push_str("()"),
            TypeKind::Never => self.out.push('!'),
            TypeKind::Infer => self.out.push('_'),
            TypeKind::Named { name, args } => {
                self.out.push_str(name);
                if !args.is_empty() {
                    self.out.push('[');
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            self.out.push_str(", ");
                        }
                        self.fmt_type(a);
                    }
                    self.out.push(']');
                }
            }
            TypeKind::Ref { is_mut, inner } => {
                self.out.push_str(if *is_mut { "&mut " } else { "&" });
                self.fmt_type(inner);
            }
            TypeKind::Slice { is_mut, inner } => {
                self.out.push_str(if *is_mut { "&mut [" } else { "&[" });
                self.fmt_type(inner);
                self.out.push(']');
            }
            TypeKind::Array { elem, len } => {
                self.out.push('[');
                self.fmt_type(elem);
                self.out.push_str(&format!("; {len}]"));
            }
            TypeKind::Tuple(ts) => {
                self.out.push('(');
                for (i, ty) in ts.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_type(ty);
                }
                self.out.push(')');
            }
            TypeKind::Fn { params, ret, .. } => {
                self.out.push_str("fn(");
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_type(p);
                }
                self.out.push_str(") -> ");
                self.fmt_type(ret);
            }
            TypeKind::Refined { var, base, pred } => {
                self.out.push_str("{ ");
                self.out.push_str(var);
                self.out.push_str(": ");
                self.fmt_type(base);
                self.out.push_str(" | ");
                self.fmt_expr(pred);
                self.out.push_str(" }");
            }
            TypeKind::DynTrait(tr) => {
                self.out.push_str("dyn ");
                self.out.push_str(tr);
            }
        }
    }

    fn fmt_block(&mut self, b: &Block) {
        self.out.push_str("{\n");
        self.indent += 1;
        for s in &b.stmts {
            self.pad();
            match &s.kind {
                StmtKind::Let { pat, is_mut, ty, init } => {
                    self.out.push_str(if *is_mut { "var " } else { "let " });
                    self.fmt_pat(pat);
                    if let Some(t) = ty {
                        self.out.push_str(": ");
                        self.fmt_type(t);
                    }
                    self.out.push_str(" = ");
                    self.fmt_expr(init);
                    self.out.push('\n');
                }
                StmtKind::Expr(e) => {
                    self.fmt_expr(e);
                    self.out.push('\n');
                }
                StmtKind::Assert { cond, msg } => {
                    self.out.push_str("assert ");
                    self.fmt_expr(cond);
                    if let Some(m) = msg {
                        self.out.push_str(", ");
                        self.fmt_expr(m);
                    }
                    self.out.push('\n');
                }
                StmtKind::Item(it) => self.fmt_item(it),
            }
        }
        if let Some(t) = &b.tail {
            self.pad();
            self.fmt_expr(t);
            self.out.push('\n');
        }
        self.indent -= 1;
        self.pad();
        self.out.push('}');
    }

    fn fmt_pat(&mut self, p: &Pattern) {
        match &p.kind {
            PatternKind::Wildcard => self.out.push('_'),
            PatternKind::Ident { name, is_mut } => {
                if *is_mut {
                    self.out.push_str("mut ");
                }
                self.out.push_str(name);
            }
            PatternKind::Int(v) => self.out.push_str(&v.to_string()),
            PatternKind::Bool(b) => self.out.push_str(if *b { "true" } else { "false" }),
            PatternKind::Char(c) => self.out.push_str(&format!("'{c}'")),
            PatternKind::Str(s) => self.out.push_str(&format!("{s:?}")),
            PatternKind::Range { lo, hi, inclusive } => {
                self.out.push_str(&format!("{lo}{}{hi}", if *inclusive { "..=" } else { ".." }));
            }
            PatternKind::Tuple(ps) => {
                self.out.push('(');
                for (i, x) in ps.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_pat(x);
                }
                self.out.push(')');
            }
            PatternKind::Variant {
                enum_name,
                variant,
                fields,
            } => {
                if let Some(en) = enum_name {
                    self.out.push_str(en);
                    self.out.push_str("::");
                }
                self.out.push_str(variant);
                match fields {
                    VariantPatternFields::Unit => {}
                    VariantPatternFields::Tuple(ps) => {
                        self.out.push('(');
                        for (i, x) in ps.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(", ");
                            }
                            self.fmt_pat(x);
                        }
                        self.out.push(')');
                    }
                    VariantPatternFields::Struct(fs) => {
                        self.out.push_str(" { ");
                        for (i, (k, v)) in fs.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(", ");
                            }
                            self.out.push_str(k);
                            self.out.push_str(": ");
                            self.fmt_pat(v);
                        }
                        self.out.push_str(" }");
                    }
                }
            }
            PatternKind::Struct { name, fields, rest } => {
                self.out.push_str(name);
                self.out.push_str(" { ");
                for (i, (k, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(k);
                    self.out.push_str(": ");
                    self.fmt_pat(v);
                }
                if *rest {
                    if !fields.is_empty() {
                        self.out.push_str(", ");
                    }
                    self.out.push_str("..");
                }
                self.out.push_str(" }");
            }
            PatternKind::Or(ps) => {
                for (i, x) in ps.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(" | ");
                    }
                    self.fmt_pat(x);
                }
            }
        }
    }

    fn fmt_expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Unit => self.out.push_str("()"),
            ExprKind::Int(v) => self.out.push_str(&v.to_string()),
            ExprKind::Float(v) => {
                let s = format!("{v}");
                self.out.push_str(&s);
                if !s.contains('.') && !s.contains('e') {
                    self.out.push_str(".0");
                }
            }
            ExprKind::Bool(b) => self.out.push_str(if *b { "true" } else { "false" }),
            ExprKind::Char(c) => self.out.push_str(&format!("{c:?}")),
            ExprKind::Str(s) => self.out.push_str(&format!("{s:?}")),
            ExprKind::Ident(s) => self.out.push_str(s),
            ExprKind::Path { segments, .. } => self.out.push_str(&segments.join("::")),
            ExprKind::Unary { op, expr } => {
                let sym = match op {
                    UnaryOp::Neg => "-",
                    UnaryOp::Not => "!",
                    UnaryOp::BitNot => "~",
                    UnaryOp::Ref => "&",
                    UnaryOp::MutRef => "&mut ",
                    UnaryOp::Deref => "*",
                };
                self.out.push_str(sym);
                self.fmt_expr(expr);
            }
            ExprKind::Binary { op, lhs, rhs } => {
                self.fmt_expr(lhs);
                self.out.push(' ');
                self.out.push_str(op.symbol());
                self.out.push(' ');
                self.fmt_expr(rhs);
            }
            ExprKind::Cast { expr, ty } => {
                self.fmt_expr(expr);
                self.out.push_str(" as ");
                self.fmt_type(ty);
            }
            ExprKind::Try(inner) => {
                self.fmt_expr(inner);
                self.out.push('?');
            }
            ExprKind::Take(inner) => {
                self.out.push_str("take ");
                self.fmt_expr(inner);
            }
            ExprKind::Call { callee, args, .. } => {
                self.fmt_expr(callee);
                self.out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_expr(a);
                }
                self.out.push(')');
            }
            ExprKind::MethodCall {
                receiver,
                method,
                args,
                ..
            } => {
                self.fmt_expr(receiver);
                self.out.push('.');
                self.out.push_str(method);
                self.out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_expr(a);
                }
                self.out.push(')');
            }
            ExprKind::Field { receiver, field } => {
                self.fmt_expr(receiver);
                self.out.push('.');
                self.out.push_str(field);
            }
            ExprKind::TupleIndex { receiver, index } => {
                self.fmt_expr(receiver);
                self.out.push_str(&format!(".{index}"));
            }
            ExprKind::Index { receiver, index } => {
                self.fmt_expr(receiver);
                self.out.push('[');
                self.fmt_expr(index);
                self.out.push(']');
            }
            ExprKind::Slice { receiver, lo, hi } => {
                self.fmt_expr(receiver);
                self.out.push('[');
                if let Some(l) = lo {
                    self.fmt_expr(l);
                }
                self.out.push_str("..");
                if let Some(h) = hi {
                    self.fmt_expr(h);
                }
                self.out.push(']');
            }
            ExprKind::StructLit { name, fields, .. } => {
                self.out.push_str(name);
                self.out.push_str(" { ");
                for (i, (k, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(k);
                    self.out.push_str(": ");
                    self.fmt_expr(v);
                }
                self.out.push_str(" }");
            }
            ExprKind::Tuple(es) => {
                self.out.push('(');
                for (i, x) in es.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_expr(x);
                }
                self.out.push(')');
            }
            ExprKind::Array(es) => {
                self.out.push('[');
                for (i, x) in es.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_expr(x);
                }
                self.out.push(']');
            }
            ExprKind::ArrayRepeat { val, count } => {
                self.out.push('[');
                self.fmt_expr(val);
                self.out.push_str(&format!("; {count}]"));
            }
            ExprKind::Block(b) => self.fmt_block(b),
            ExprKind::If { cond, then_br, else_br } => {
                self.out.push_str("if ");
                self.fmt_expr(cond);
                self.out.push(' ');
                self.fmt_block(then_br);
                if let Some(eb) = else_br {
                    self.out.push_str(" else ");
                    self.fmt_expr(eb);
                }
            }
            ExprKind::While { cond, invariant, body } => {
                self.out.push_str("while ");
                self.fmt_expr(cond);
                if let Some(inv) = invariant {
                    self.out.push_str(" invariant ");
                    self.fmt_expr(inv);
                }
                self.out.push(' ');
                self.fmt_block(body);
            }
            ExprKind::Loop { body } => {
                self.out.push_str("loop ");
                self.fmt_block(body);
            }
            ExprKind::For {
                var,
                start,
                end,
                inclusive,
                body,
                ..
            } => {
                self.out.push_str(&format!("for {var} in "));
                self.fmt_expr(start);
                self.out.push_str(if *inclusive { "..=" } else { ".." });
                self.fmt_expr(end);
                self.out.push(' ');
                self.fmt_block(body);
            }
            ExprKind::ParallelFor { start, end, var, body } => {
                self.out.push_str(&format!("parallel_for {var} in "));
                self.fmt_expr(start);
                self.out.push_str("..");
                self.fmt_expr(end);
                self.out.push(' ');
                self.fmt_block(body);
            }
            ExprKind::Match { scrutinee, arms } => {
                self.out.push_str("match ");
                self.fmt_expr(scrutinee);
                self.out.push_str(" {\n");
                self.indent += 1;
                for arm in arms {
                    self.pad();
                    self.fmt_pat(&arm.pat);
                    if let Some(g) = &arm.guard {
                        self.out.push_str(" if ");
                        self.fmt_expr(g);
                    }
                    self.out.push_str(" => ");
                    self.fmt_expr(&arm.body);
                    self.out.push_str(",\n");
                }
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            ExprKind::Closure { params, ret, body } => {
                self.out.push('|');
                for (i, (n, t)) in params.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(n);
                    if let Some(ty) = t {
                        self.out.push_str(": ");
                        self.fmt_type(ty);
                    }
                }
                self.out.push('|');
                if let Some(r) = ret {
                    self.out.push_str(" -> ");
                    self.fmt_type(r);
                }
                self.out.push(' ');
                self.fmt_expr(body);
            }
            ExprKind::Return(v) => {
                self.out.push_str("return");
                if let Some(e) = v {
                    self.out.push(' ');
                    self.fmt_expr(e);
                }
            }
            ExprKind::Break(v) => {
                self.out.push_str("break");
                if let Some(e) = v {
                    self.out.push(' ');
                    self.fmt_expr(e);
                }
            }
            ExprKind::Continue => self.out.push_str("continue"),
            ExprKind::Become(c) => {
                self.out.push_str("become ");
                self.fmt_expr(c);
            }
            ExprKind::Perform { effect, op, args } => {
                self.out.push_str(&format!("perform {effect}.{op}("));
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.fmt_expr(a);
                }
                self.out.push(')');
            }
            ExprKind::Handle { body, arms } => {
                self.out.push_str("handle ");
                self.fmt_block(body);
                self.out.push_str(" with {\n");
                self.indent += 1;
                for arm in arms {
                    self.pad();
                    self.out.push_str(&format!(
                        "{}.{}({}) => ",
                        arm.effect,
                        arm.op,
                        arm.params.join(", ")
                    ));
                    self.fmt_expr(&arm.body);
                    self.out.push_str(",\n");
                }
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            ExprKind::Resume(v) => {
                self.out.push_str("resume(");
                self.fmt_expr(v);
                self.out.push(')');
            }
            ExprKind::Spawn(b) => {
                self.out.push_str("spawn ");
                self.fmt_block(b);
            }
        }
    }
}
