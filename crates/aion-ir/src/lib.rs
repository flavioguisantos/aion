//! Bounded scalar IR with checked arithmetic and experimental local package linking.
mod resource;
use aion_syntax::{
    Span,
    m1::{self, Exit, Expr, ExprKind, Statement, Type},
};
pub use resource::{emit_resource_module, emit_with_scalar_library};
use std::{collections::BTreeMap, fmt::Write};

#[derive(Clone, Debug)]
enum Op {
    RejectLess(usize, usize, String),
    Argument(usize),
    Constant(i32),
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
}

#[derive(Debug)]
struct Instruction {
    op: Op,
    ty: Type,
    span: Span,
}

#[derive(Debug)]
pub struct Function {
    params: Vec<Type>,
    instructions: Vec<Instruction>,
    result: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Error {
    pub code: String,
    pub span: Option<Span>,
}
impl Error {
    fn at(code: &'static str, span: Span) -> Self {
        Self {
            code: code.into(),
            span: Some(span),
        }
    }
    fn global(code: &'static str) -> Self {
        Self {
            code: code.into(),
            span: None,
        }
    }
}

struct Builder<'a> {
    locals: BTreeMap<&'a str, usize>,
    instructions: Vec<Instruction>,
    modules: &'a BTreeMap<&'a str, m1::Module<'a>>,
    current: &'a str,
    calls: usize,
    depth: usize,
    expr_depth: usize,
}

impl<'a> Builder<'a> {
    fn push(&mut self, op: Op, span: Span) -> Result<usize, Error> {
        // Bound generated source and the work delegated to the host compiler.
        if self.instructions.len() >= 256 {
            return Err(Error::at("E-IR-LIMIT", span));
        }
        let reg = self.instructions.len();
        self.instructions.push(Instruction {
            op,
            ty: Type::I32,
            span,
        });
        Ok(reg)
    }
    fn inline(
        &mut self,
        package: &'a str,
        f: &'a m1::Function<'a>,
        args: Vec<usize>,
    ) -> Result<usize, Error> {
        self.calls += 1;
        if self.calls > 256 || self.depth >= 8 {
            return Err(Error::at("E-IR-LIMIT", f.name.span));
        }
        if f.params.len() != args.len()
            || f.params.iter().any(|p| p.1 != Type::I32)
            || f.result != Type::I32
            || !f.effects.is_empty()
        {
            return Err(Error::at("E-IR-UNSUPPORTED", f.name.span));
        }
        self.depth += 1;
        let previous = std::mem::replace(&mut self.current, package);
        let saved = std::mem::take(&mut self.locals);
        for ((name, _), reg) in f.params.iter().zip(args) {
            self.locals.insert(name.text, reg);
        }
        for stmt in &f.statements {
            match stmt {
                Statement::Bind {
                    name,
                    mutable: false,
                    value,
                    ..
                } => {
                    let reg = self.expr(value)?;
                    self.locals.insert(name.text, reg);
                }
                Statement::Reject { condition, code } => {
                    let ExprKind::Binary(left, op, right) = &condition.kind else {
                        return Err(Error::at("E-IR-UNSUPPORTED", condition.span));
                    };
                    if op.text != "<" {
                        return Err(Error::at("E-IR-UNSUPPORTED", op.span));
                    }
                    let a = self.expr(left)?;
                    let b = self.expr(right)?;
                    self.push(
                        Op::RejectLess(a, b, format!("E-DOMAIN-{}", code.text)),
                        code.span,
                    )?;
                }
                _ => return Err(Error::at("E-IR-UNSUPPORTED", f.name.span)),
            }
        }
        let Exit::Return(value) = &f.exit else {
            return Err(Error::at("E-IR-UNSUPPORTED", f.name.span));
        };
        let result = self.expr(value)?;
        self.locals = saved;
        self.current = previous;
        self.depth -= 1;
        Ok(result)
    }
    fn expr(&mut self, e: &'a Expr<'a>) -> Result<usize, Error> {
        if self.expr_depth >= 32 {
            return Err(Error::at("E-IR-LIMIT", e.span));
        }
        self.expr_depth += 1;
        let result = self.expr_inner(e);
        self.expr_depth -= 1;
        result
    }
    fn expr_inner(&mut self, e: &'a Expr<'a>) -> Result<usize, Error> {
        let op = match &e.kind {
            ExprKind::Call(name, args) if !self.modules.is_empty() => {
                let module = &self.modules[self.current];
                let dep = module
                    .imports
                    .iter()
                    .find(|(_, sym)| sym.text == name.text)
                    .map(|(pkg, _)| pkg.text);
                let package = dep.unwrap_or(self.current);
                let f = self
                    .modules
                    .get(package)
                    .and_then(|m| {
                        m.functions
                            .iter()
                            .find(|f| f.name.text == name.text && (dep.is_none() || f.public))
                    })
                    .ok_or(Error::at("E-IR-IMPORT", name.span))?;
                let args = args
                    .iter()
                    .map(|a| self.expr(a))
                    .collect::<Result<_, _>>()?;
                return self.inline(package, f, args);
            }
            ExprKind::Integer(v) => Op::Constant(*v),
            ExprKind::Local(n) => {
                return self
                    .locals
                    .get(n.text)
                    .copied()
                    .ok_or(Error::at("E-IR-LOCAL", n.span));
            }
            ExprKind::Binary(a, op, b) => {
                let a = self.expr(a)?;
                let b = self.expr(b)?;
                match op.text {
                    "+" => Op::Add(a, b),
                    "-" => Op::Sub(a, b),
                    "*" => Op::Mul(a, b),
                    _ => return Err(Error::at("E-IR-UNSUPPORTED", op.span)),
                }
            }
            _ => return Err(Error::at("E-IR-UNSUPPORTED", e.span)),
        };
        self.push(op, e.span)
    }
}

pub fn lower(source: &str) -> Result<Function, Error> {
    let module = m1::parse(source).map_err(|e| Error::at(e.code, e.span))?;
    aion_syntax::check_module(&module)
        .map_err(|errors| Error::at(errors[0].code, errors[0].span))?;
    let [f] = module.functions.as_slice() else {
        return Err(Error::global("E-IR-UNSUPPORTED"));
    };
    if !f.public
        || !f.effects.is_empty()
        || f.result != Type::I32
        || f.params.iter().any(|p| p.1 != Type::I32)
    {
        return Err(Error::at("E-IR-UNSUPPORTED", f.name.span));
    }
    let mut builder = Builder {
        locals: BTreeMap::new(),
        instructions: Vec::new(),
        modules: &BTreeMap::new(),
        current: "",
        calls: 0,
        depth: 0,
        expr_depth: 0,
    };
    for (i, (name, _)) in f.params.iter().enumerate() {
        let reg = builder.push(Op::Argument(i), name.span)?;
        builder.locals.insert(name.text, reg);
    }
    for stmt in &f.statements {
        let Statement::Bind {
            name,
            mutable: false,
            value,
            ..
        } = stmt
        else {
            return Err(Error::at("E-IR-UNSUPPORTED", f.name.span));
        };
        let reg = builder.expr(value)?;
        builder.locals.insert(name.text, reg);
    }
    let Exit::Return(value) = &f.exit else {
        return Err(Error::at("E-IR-UNSUPPORTED", f.name.span));
    };
    let result = builder.expr(value)?;
    let ir = Function {
        params: f.params.iter().map(|p| p.1).collect(),
        instructions: builder.instructions,
        result,
    };
    ir.validate()?;
    Ok(ir)
}

/// Link an already type-checked project. The caller validates the manifest graph.
pub fn link<'a>(
    modules: &'a BTreeMap<&'a str, m1::Module<'a>>,
    root: &'a str,
) -> Result<Function, Error> {
    let f = modules
        .get(root)
        .and_then(|m| {
            m.functions
                .iter()
                .find(|f| f.public && f.name.text == "main")
        })
        .ok_or(Error::global("E-IR-ENTRY"))?;
    let mut builder = Builder {
        locals: BTreeMap::new(),
        instructions: vec![],
        modules,
        current: root,
        calls: 0,
        depth: 0,
        expr_depth: 0,
    };
    let args = f
        .params
        .iter()
        .enumerate()
        .map(|(i, (n, _))| builder.push(Op::Argument(i), n.span))
        .collect::<Result<_, _>>()?;
    let result = builder.inline(root, f, args)?;
    let ir = Function {
        params: f.params.iter().map(|p| p.1).collect(),
        instructions: builder.instructions,
        result,
    };
    ir.validate()?;
    Ok(ir)
}

impl Function {
    fn validate(&self) -> Result<(), Error> {
        for (i, inst) in self.instructions.iter().enumerate() {
            let defined = |r: usize| r < i && self.instructions[r].ty == Type::I32;
            let valid = match inst.op {
                Op::Argument(n) => self.params.get(n) == Some(&Type::I32),
                Op::Constant(_) => true,
                Op::RejectLess(a, b, _) => defined(a) && defined(b),
                Op::Add(a, b) | Op::Sub(a, b) | Op::Mul(a, b) => defined(a) && defined(b),
            };
            if inst.ty != Type::I32 || !valid {
                return Err(Error::at("E-IR-INVALID", inst.span));
            }
        }
        if self.instructions.get(self.result).map(|r| r.ty) != Some(Type::I32) {
            return Err(Error::global("E-IR-INVALID"));
        }
        Ok(())
    }

    pub fn evaluate(&self, args: &[i32]) -> Result<i32, Error> {
        self.validate()?;
        if args.len() != self.params.len() {
            return Err(Error::global("E-ARGUMENTS"));
        }
        let mut regs: Vec<i32> = Vec::with_capacity(self.instructions.len());
        for inst in &self.instructions {
            let value = match inst.op {
                Op::Argument(n) => Some(args[n]),
                Op::Constant(n) => Some(n),
                Op::RejectLess(a, b, ref code) => {
                    if regs[a] < regs[b] {
                        return Err(Error {
                            code: code.clone(),
                            span: Some(inst.span),
                        });
                    }
                    Some(regs[a])
                }
                Op::Add(a, b) => regs[a].checked_add(regs[b]),
                Op::Sub(a, b) => regs[a].checked_sub(regs[b]),
                Op::Mul(a, b) => regs[a].checked_mul(regs[b]),
            };
            regs.push(value.ok_or(Error::at("E-OVERFLOW", inst.span))?);
        }
        Ok(regs[self.result])
    }

    /// Emit numeric operands and compiler-owned symbols only.
    pub fn emit_rust(&self) -> Result<String, Error> {
        self.emit(None)
    }
    pub fn emit_adapter(&self, target: &str) -> Result<String, Error> {
        let cfg = match target {
            "linux-x86_64" => r#"all(target_os="linux",target_arch="x86_64")"#,
            "wasm32-wasip1" => r#"all(target_os="wasi",target_arch="wasm32",target_env="p1")"#,
            _ => return Err(Error::global("E-IR-TARGET")),
        };
        self.emit(Some(cfg))
    }
    fn emit(&self, cfg: Option<&str>) -> Result<String, Error> {
        self.validate()?;
        let mut out = if let Some(cfg) = cfg {
            format!(
                "#![forbid(unsafe_code)]\n#[cfg(not({cfg}))]\ncompile_error!(\"Wrong adapter target\");\n#[allow(unused_variables)]\nfn eval(args: &[i32]) -> Result<i32, &'static str> {{\n"
            )
        } else {
            String::from(
                "#![forbid(unsafe_code)]\n#[allow(unused_variables)]\nfn eval(args: &[i32]) -> Option<i32> {\n",
            )
        };
        let checked = if cfg.is_some() {
            ".ok_or(\"E-OVERFLOW\")?"
        } else {
            "?"
        };
        for (i, inst) in self.instructions.iter().enumerate() {
            let rhs = match inst.op {
                Op::Argument(n) => format!("args[{n}]"),
                Op::Constant(n) => n.to_string(),
                Op::RejectLess(a, b, ref code) => {
                    if cfg.is_none() {
                        return Err(Error::global("E-IR-UNSUPPORTED"));
                    }
                    writeln!(out, "    if r{a} < r{b} {{ return Err({code:?}); }}").unwrap();
                    format!("r{a}")
                }
                Op::Add(a, b) => format!("r{a}.checked_add(r{b}){checked}"),
                Op::Sub(a, b) => format!("r{a}.checked_sub(r{b}){checked}"),
                Op::Mul(a, b) => format!("r{a}.checked_mul(r{b}){checked}"),
            };
            writeln!(out, "    let r{i}: i32 = {rhs};").unwrap();
        }
        if cfg.is_some() {
            writeln!(out, "    Ok(r{})\n}}", self.result).unwrap();
            out.push_str(
                &include_str!("adapter.rs.txt")
                    .replace("ARG_COUNT", &self.params.len().to_string()),
            );
            return Ok(out);
        }
        writeln!(out, "    Some(r{})\n}}", self.result).unwrap();
        out.push_str(
            &include_str!("driver.rs.txt").replace("ARG_COUNT", &self.params.len().to_string()),
        );
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifier_rejects_self_reference_types_and_missing_result() {
        let mut ir = lower("module x; pub fn f()->i32{return 1;}").unwrap();
        ir.instructions[0].op = Op::Add(0, 0);
        assert_eq!(ir.emit_rust().unwrap_err().code, "E-IR-INVALID");
        ir.instructions[0].op = Op::Constant(1);
        ir.instructions[0].ty = Type::Bool;
        assert!(ir.evaluate(&[]).is_err());
        ir.instructions[0].ty = Type::I32;
        ir.result = 5;
        assert!(ir.validate().is_err());
    }
    #[test]
    fn checked_arithmetic_and_argument_binding() {
        let ir = lower("module x; pub fn f(a:i32,b:i32)->i32{let t=a*b; return t+4-1;}").unwrap();
        assert_eq!(ir.evaluate(&[3, 125]), Ok(378));
        assert_eq!(ir.evaluate(&[i32::MAX, 1]).unwrap_err().code, "E-OVERFLOW");
        assert_eq!(ir.evaluate(&[0]).unwrap_err().code, "E-ARGUMENTS");
    }
    #[test]
    fn reject_unsupported_or_invalid_programs() {
        for src in [
            "fn f()->i32{return 1;}",
            "pub fn f()->i32 effects [network] {return 1;}",
            "pub fn f(r:Resource)->i32{return 1;}",
            "pub fn f()->bool{return true;}",
            "pub fn f()->i32{var x=0;return x;}",
            "pub fn f()->i32{return missing;}",
            "pub fn f()->i32{return true;}",
        ] {
            assert!(lower(&format!("module x; {src}")).is_err());
        }
    }
}
