//! Experimental single-module backend. Rust owns each host payload and lowers
//! moves, checked exits and scope cleanup. No raw handles enter AION expressions.
use aion_syntax::{
    Diagnostic, Span,
    m1::{self, Exit, Expr, ExprKind, Function, Statement, Type},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

fn unsupported(span: Span, message: &str) -> Vec<Diagnostic> {
    vec![Diagnostic {
        code: "E-RESOURCE-001",
        span,
        message: message.into(),
        related: None,
        suggestion: "Use a small acyclic module without external effects".into(),
    }]
}

fn rust_type(ty: Type) -> &'static str {
    match ty {
        Type::Resource => "Resource<T>",
        Type::Shared => "&Resource<T>",
        Type::Exclusive => "&mut Resource<T>",
        Type::I32 => "i32",
        Type::Bool => "bool",
    }
}

#[derive(Default)]
struct Emitter<'a> {
    borrowed: BTreeSet<&'a str>,
    calls: Vec<&'a str>,
}

impl<'a> Emitter<'a> {
    fn expr(&mut self, expr: &Expr<'a>) -> String {
        match &expr.kind {
            ExprKind::Integer(n) => format!("{n}i32"),
            ExprKind::Boolean(b) => b.to_string(),
            ExprKind::Local(n) => format!("v_{}", n.text),
            ExprKind::Borrow(n, exclusive) => {
                let access = if *exclusive { "mut " } else { "" };
                let deref = if self.borrowed.contains(n.text) {
                    "*"
                } else {
                    ""
                };
                format!("&{access}{deref}v_{}", n.text)
            }
            ExprKind::Call(n, args) => {
                self.calls.push(n.text);
                let args = args
                    .iter()
                    .map(|a| self.expr(a))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("aion_{}::<T>({args})?", n.text)
            }
            ExprKind::Binary(a, op, b) => {
                let a = self.expr(a);
                let b = self.expr(b);
                let method = match op.text {
                    "+" => "checked_add",
                    "-" => "checked_sub",
                    "*" => "checked_mul",
                    "==" | "<" => return format!("({a} {} {b})", op.text),
                    _ => unreachable!("operators are fixed by the parser"),
                };
                format!("({a}).{method}({b}).ok_or(\"E-OVERFLOW\")?")
            }
        }
    }

    fn function(&mut self, f: &Function<'a>, out: &mut String) {
        let visibility = if f.public { "pub " } else { "" };
        write!(out, "{visibility}fn aion_{}<T>(", f.name.text).unwrap();
        for (n, ty) in &f.params {
            if matches!(ty, Type::Shared | Type::Exclusive) {
                self.borrowed.insert(n.text);
            }
            write!(out, "v_{}: {},", n.text, rust_type(*ty)).unwrap();
        }
        writeln!(out, ") -> Result<{}, &'static str> {{", rust_type(f.result)).unwrap();
        for stmt in &f.statements {
            match stmt {
                Statement::Bind {
                    name,
                    mutable,
                    value,
                    ..
                } => {
                    let modifier = if *mutable { "mut " } else { "" };
                    writeln!(out, "let {modifier}v_{} = {};", name.text, self.expr(value)).unwrap();
                }
                Statement::Assign { name, value } => {
                    writeln!(out, "v_{} = {};", name.text, self.expr(value)).unwrap();
                }
                Statement::Reject { condition, code } => {
                    writeln!(
                        out,
                        "if {} {{ return Err(\"E-DOMAIN-{}\"); }}",
                        self.expr(condition),
                        code.text
                    )
                    .unwrap();
                }
            }
        }
        match &f.exit {
            Exit::Return(e) => writeln!(out, "Ok({})", self.expr(e)).unwrap(),
            Exit::Branch { condition, yes, no } => writeln!(
                out,
                "if {} {{ Ok({}) }} else {{ Ok({}) }}",
                self.expr(condition),
                self.expr(yes),
                self.expr(no)
            )
            .unwrap(),
        }
        out.push_str("}\n");
    }
}

/// Emit a Rust module for an explicitly supplied host resource type. Accept
/// source only, so all interpolated identifiers pass through the AION lexer.
pub fn emit_resource_module(source: &str) -> Result<String, Vec<Diagnostic>> {
    if source.len() > 32768 {
        let start = aion_syntax::Position { line: 1, column: 1 };
        return Err(unsupported(
            Span { start, end: start },
            "Resource module exceeds 32 KiB",
        ));
    }
    let module = m1::parse(source).map_err(|e| vec![e])?;
    if module.functions.len() > 64 {
        return Err(unsupported(
            module.name.span,
            "Resource module exceeds 64 functions",
        ));
    }
    aion_syntax::check_module(&module)?;
    let mut out = String::from(
        "#[forbid(unsafe_code)]\n#[allow(unused_variables, unused_mut, unused_assignments, unused_parens, non_snake_case, dead_code)]\npub mod aion {\npub struct Resource<T>(pub T);\n",
    );
    let mut graph = BTreeMap::new();
    for f in &module.functions {
        if !f.effects.is_empty() {
            return Err(unsupported(
                f.name.span,
                "External effects are unavailable in resource modules",
            ));
        }
        let mut emitter = Emitter::default();
        emitter.function(f, &mut out);
        graph.insert(f.name.text, emitter.calls);
    }
    // Sum both arms conservatively, counting repeated call sites separately.
    let mut costs = BTreeMap::new();
    while costs.len() != graph.len() {
        let before = costs.len();
        for (&name, calls) in &graph {
            if costs.contains_key(name) {
                continue;
            }
            let mut cost = 1usize;
            for callee in calls {
                let Some(child) = costs.get(callee) else {
                    cost = 0;
                    break;
                };
                cost += child;
                if cost > 4096 {
                    return Err(unsupported(
                        module.name.span,
                        "Resource call budget exceeded",
                    ));
                }
            }
            if cost > 0 {
                costs.insert(name, cost);
            }
        }
        if before == costs.len() {
            return Err(unsupported(
                module.name.span,
                "Recursive resource calls are unsupported",
            ));
        }
    }
    out.push_str("}\n");
    Ok(out)
}
