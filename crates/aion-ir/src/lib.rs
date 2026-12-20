//! M2 experiment: straight-line typed scalar operations only.
use aion_syntax::{
    Span,
    m1::{self, Exit, Expr, ExprKind, Statement, Type},
};
use std::{collections::BTreeMap, fmt::Write};

#[derive(Clone, Copy, Debug)]
enum Op {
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
    pub code: &'static str,
    pub span: Option<Span>,
}
impl Error {
    fn at(code: &'static str, span: Span) -> Self {
        Self {
            code,
            span: Some(span),
        }
    }
    fn global(code: &'static str) -> Self {
        Self { code, span: None }
    }
}

struct Builder<'a> {
    locals: BTreeMap<&'a str, usize>,
    instructions: Vec<Instruction>,
}

impl Builder<'_> {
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
    fn expr(&mut self, e: &Expr<'_>) -> Result<usize, Error> {
        let op = match &e.kind {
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

impl Function {
    fn validate(&self) -> Result<(), Error> {
        for (i, inst) in self.instructions.iter().enumerate() {
            let defined = |r: usize| r < i && self.instructions[r].ty == Type::I32;
            let valid = match inst.op {
                Op::Argument(n) => self.params.get(n) == Some(&Type::I32),
                Op::Constant(_) => true,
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
        self.validate()?;
        let mut out = String::from(
            "#![forbid(unsafe_code)]\n#[allow(unused_variables)]\nfn eval(args: &[i32]) -> Option<i32> {\n",
        );
        for (i, inst) in self.instructions.iter().enumerate() {
            let rhs = match inst.op {
                Op::Argument(n) => format!("args[{n}]"),
                Op::Constant(n) => n.to_string(),
                Op::Add(a, b) => format!("r{a}.checked_add(r{b})?"),
                Op::Sub(a, b) => format!("r{a}.checked_sub(r{b})?"),
                Op::Mul(a, b) => format!("r{a}.checked_mul(r{b})?"),
            };
            writeln!(out, "    let r{i}: i32 = {rhs};").unwrap();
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
