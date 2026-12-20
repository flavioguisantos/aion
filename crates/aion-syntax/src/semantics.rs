use crate::{
    Diagnostic, Node, Span,
    m1::{self, Exit, Expr, ExprKind, Function, Statement, Type},
};
use std::collections::BTreeMap;

const MAX_ERRORS: usize = 32;
struct Local {
    ty: Option<Type>,
    mutable: bool,
    span: Span,
}
#[derive(Default)]
struct Checker<'a> {
    functions: BTreeMap<&'a str, &'a Function<'a>>,
    locals: BTreeMap<&'a str, Local>,
    errors: Vec<Diagnostic>,
}

/// Check one module without following imports, executing functions or reading files.
pub fn check(source: &str) -> Result<(), Vec<Diagnostic>> {
    let module = m1::parse(source).map_err(|err| vec![err])?;
    check_module(&module)
}

pub fn check_module(module: &m1::Module<'_>) -> Result<(), Vec<Diagnostic>> {
    let mut checker = Checker::default();
    for function in &module.functions {
        if let Some(previous) = checker.functions.get(function.name.text) {
            checker.duplicate(function.name, previous.name.span);
        } else {
            checker.functions.insert(function.name.text, function);
        }
    }
    for function in &module.functions {
        checker.function(function);
    }
    if checker.errors.is_empty() {
        return Ok(());
    }
    checker
        .errors
        .sort_by_key(|e| (e.span.start, e.span.end, e.code));
    Err(checker.errors)
}

impl<'a> Checker<'a> {
    fn error(
        &mut self,
        code: &'static str,
        span: Span,
        message: String,
        suggestion: &str,
        related: Option<Span>,
    ) {
        if self.errors.len() < MAX_ERRORS {
            self.errors.push(Diagnostic {
                code,
                span,
                message,
                suggestion: suggestion.into(),
                related: related.map(Box::new),
            });
        }
    }
    fn duplicate(&mut self, name: Node<'_>, previous: Span) {
        self.error(
            "E-RESOLVE-002",
            name.span,
            format!("Duplicate declaration of {}", name.text),
            "Rename this declaration or remove it",
            Some(previous),
        );
    }
    fn declare(&mut self, name: Node<'a>, ty: Option<Type>, mutable: bool) {
        if let Some(previous) = self.locals.get(name.text) {
            self.duplicate(name, previous.span);
        } else {
            self.locals.insert(
                name.text,
                Local {
                    ty,
                    mutable,
                    span: name.span,
                },
            );
        }
    }
    fn unknown(&mut self, node: Node<'_>) {
        self.error(
            "E-RESOLVE-001",
            node.span,
            format!("Unknown local {}", node.text),
            "Declare this value before use",
            None,
        );
    }
    fn require(&mut self, span: Span, expected: Type, actual: Option<Type>) {
        if let Some(found) = actual
            && expected != found
        {
            self.error(
                "E-TYPE-001",
                span,
                format!("Expected {}, found {}", expected.name(), found.name()),
                "Use a value of the expected type",
                None,
            );
        }
    }
    fn typed(&mut self, expr: &Expr<'a>, expected: Type) {
        let actual = self.infer(expr);
        self.require(expr.span, expected, actual);
    }
    fn function(&mut self, f: &Function<'a>) {
        self.locals.clear();
        for &(name, ty) in &f.params {
            self.declare(name, Some(ty), false);
        }
        for stmt in &f.statements {
            match stmt {
                Statement::Bind {
                    name,
                    mutable,
                    annotation,
                    value,
                } => {
                    let inferred = self.infer(value);
                    if let Some(expected) = annotation {
                        self.require(value.span, *expected, inferred);
                    }
                    self.declare(*name, annotation.or(inferred), *mutable);
                }
                Statement::Assign { name, value } => {
                    let actual = self.infer(value);
                    if let Some(local) = self.locals.get(name.text) {
                        if !local.mutable {
                            self.error(
                                "E-MUT-001",
                                name.span,
                                format!("Cannot assign to {}", name.text),
                                "Use a mutable local declared with var",
                                Some(local.span),
                            );
                        } else if let Some(expected) = local.ty {
                            self.require(value.span, expected, actual);
                        }
                    } else {
                        self.unknown(*name);
                    }
                }
            }
        }
        match &f.exit {
            Exit::Return(value) => self.typed(value, f.result),
            Exit::Branch { condition, yes, no } => {
                self.typed(condition, Type::Bool);
                self.typed(yes, f.result);
                self.typed(no, f.result);
            }
        }
    }
    fn infer(&mut self, expr: &Expr<'a>) -> Option<Type> {
        match &expr.kind {
            ExprKind::Integer(_) => Some(Type::I32),
            ExprKind::Boolean(_) => Some(Type::Bool),
            ExprKind::Local(name) => match self.locals.get(name.text) {
                Some(local) => local.ty,
                None => {
                    self.unknown(*name);
                    None
                }
            },
            ExprKind::Call(name, args) => {
                let signature = self.functions.get(name.text).copied();
                match signature {
                    None => self.error(
                        "E-RESOLVE-003",
                        name.span,
                        format!("Unknown function {}", name.text),
                        "Declare this function in the module",
                        None,
                    ),
                    Some(f) if f.params.len() != args.len() => self.error(
                        "E-CALL-001",
                        name.span,
                        format!(
                            "Expected {} arguments, found {}",
                            f.params.len(),
                            args.len()
                        ),
                        "Match the declared parameter list",
                        Some(f.name.span),
                    ),
                    _ => (),
                }
                for (index, arg) in args.iter().enumerate() {
                    let actual = self.infer(arg);
                    if let Some((_, ty)) = signature.and_then(|f| f.params.get(index)) {
                        self.require(arg.span, *ty, actual);
                    }
                }
                signature.map(|f| f.result)
            }
            ExprKind::Binary(lhs, op, rhs) => {
                if op.text == "==" {
                    let left = self.infer(lhs);
                    let right = self.infer(rhs);
                    if let Some(expected) = left {
                        self.require(rhs.span, expected, right);
                    }
                    Some(Type::Bool)
                } else {
                    self.typed(lhs, Type::I32);
                    self.typed(rhs, Type::I32);
                    Some(if op.text == "<" {
                        Type::Bool
                    } else {
                        Type::I32
                    })
                }
            }
        }
    }
}
