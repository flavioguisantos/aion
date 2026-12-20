use crate::{
    Diagnostic, Node, Span,
    m1::{self, Exit, Expr, ExprKind, Function, Statement, Type},
};
use std::collections::BTreeMap;

const MAX_ERRORS: usize = 32;
#[derive(Clone, Copy)]
struct Local {
    moved: Option<Span>,
    ty: Option<Type>,
    mutable: bool,
    span: Span,
}
#[derive(Default)]
struct Checker<'a> {
    functions: BTreeMap<&'a str, &'a Function<'a>>,
    imports: BTreeMap<&'a str, Span>,
    locals: BTreeMap<&'a str, Local>,
    errors: Vec<Diagnostic>,
    effects: &'a [Node<'a>],
    loans: BTreeMap<&'a str, (bool, Span)>,
}

/// Check one module without following imports, executing functions or reading files.
pub fn check(source: &str) -> Result<(), Vec<Diagnostic>> {
    let module = m1::parse(source).map_err(|err| vec![err])?;
    check_module(&module)
}

pub fn check_module(module: &m1::Module<'_>) -> Result<(), Vec<Diagnostic>> {
    check_with_dependencies(module, &BTreeMap::new())
}

/// Only the direct dependencies of this module may supply public functions.
pub fn check_with_dependencies<'a>(
    module: &'a m1::Module<'a>,
    dependencies: &BTreeMap<&str, &'a m1::Module<'a>>,
) -> Result<(), Vec<Diagnostic>> {
    let mut checker = Checker::default();
    for function in &module.functions {
        if let Some(previous) = checker.functions.get(function.name.text) {
            checker.duplicate(function.name, previous.name.span);
        } else {
            checker.functions.insert(function.name.text, function);
        }
    }
    let mut exports = BTreeMap::new();
    for &(package, symbol) in &module.imports {
        let Some(dep) = dependencies.get(package.text) else {
            checker.error(
                "E-IMPORT-001",
                package.span,
                format!("Undeclared package {}", package.text),
                "Check the project directory and declare a direct dependency",
                None,
            );
            continue;
        };
        let public = exports.entry(package.text).or_insert_with(|| {
            dep.functions
                .iter()
                .filter(|f| f.public)
                .map(|f| (f.name.text, f))
                .collect::<BTreeMap<_, _>>()
        });
        let Some(&export) = public.get(symbol.text) else {
            checker.error(
                "E-IMPORT-002",
                symbol.span,
                format!("Missing public function {}", symbol.text),
                "Import a public function from this package",
                None,
            );
            continue;
        };
        if let Some(previous) = checker.functions.get(symbol.text) {
            checker.duplicate(
                symbol,
                checker
                    .imports
                    .get(symbol.text)
                    .copied()
                    .unwrap_or(previous.name.span),
            );
        } else {
            checker.functions.insert(symbol.text, export);
            checker.imports.insert(symbol.text, symbol.span);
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
                    moved: None,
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
    fn function(&mut self, f: &'a Function<'a>) {
        self.locals.clear();
        self.effects = &f.effects;
        for &(name, ty) in &f.params {
            self.declare(name, Some(ty), false);
        }
        for stmt in &f.statements {
            match stmt {
                Statement::Reject { condition, .. } => self.typed(condition, Type::Bool),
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
                    if let Some(local) = self.locals.get_mut(name.text) {
                        if !local.mutable {
                            let declared = local.span;
                            self.error(
                                "E-MUT-001",
                                name.span,
                                format!("Cannot assign to {}", name.text),
                                "Use a mutable local declared with var",
                                Some(declared),
                            );
                        } else if let Some(expected) = local.ty {
                            local.moved = None;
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
                let after_condition = self.locals.clone();
                self.typed(yes, f.result);
                self.locals = after_condition;
                self.typed(no, f.result);
            }
        }
    }
    fn access(&mut self, name: Node<'a>, borrow: Option<bool>) -> Option<Type> {
        let Some(local) = self.locals.get_mut(name.text) else {
            self.unknown(name);
            return None;
        };
        let ty = local.ty?;
        let declared = local.span;
        if let Some(first) = local.moved {
            self.error(
                "E-OWN-001",
                name.span,
                format!("{} was already moved", name.text),
                "Use the new owner or borrow before moving",
                Some(first),
            );
            return None;
        }
        if let Some(&(exclusive, first)) = self.loans.get(name.text)
            && (exclusive || borrow != Some(false))
        {
            self.error(
                "E-OWN-002",
                name.span,
                format!("Conflicting access to {}", name.text),
                "Finish the previous call before accessing this resource",
                Some(first),
            );
            return None;
        }
        match (ty, borrow) {
            (Type::Resource, None) => {
                local.moved = Some(name.span);
                Some(ty)
            }
            (Type::I32 | Type::Bool, None) => Some(ty),
            (Type::Resource | Type::Exclusive | Type::Shared, Some(false)) => Some(Type::Shared),
            (Type::Exclusive, Some(true)) => Some(Type::Exclusive),
            (Type::Resource, Some(true)) if local.mutable => Some(Type::Exclusive),
            _ => {
                self.error(
                    "E-OWN-003",
                    name.span,
                    format!("Invalid access to {}", name.text),
                    "Borrow a resource explicitly and use a mutable owner for exclusive access",
                    Some(declared),
                );
                None
            }
        }
    }
    fn infer(&mut self, expr: &Expr<'a>) -> Option<Type> {
        match &expr.kind {
            ExprKind::Integer(_) => Some(Type::I32),
            ExprKind::Boolean(_) => Some(Type::Bool),
            ExprKind::Local(name) => self.access(*name, None),
            ExprKind::Borrow(name, _) => {
                self.error(
                    "E-OWN-003",
                    name.span,
                    "Borrow outside a call".into(),
                    "Borrow only in a call argument",
                    None,
                );
                None
            }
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
                        Some(self.imports.get(name.text).copied().unwrap_or(f.name.span)),
                    ),
                    _ => (),
                }
                if let Some(f) = signature {
                    for effect in &f.effects {
                        if !self.effects.iter().any(|e| e.text == effect.text) {
                            self.error(
                                "E-EFFECT-001",
                                name.span,
                                format!("Call to {} requires effect {}", name.text, effect.text),
                                "Declare the required effect on the caller or remove the call",
                                Some(self.imports.get(name.text).copied().unwrap_or(effect.span)),
                            );
                        }
                    }
                }
                // Keep earlier argument loans active through nested calls.
                let mut acquired = Vec::new();
                for (index, arg) in args.iter().enumerate() {
                    let actual = if let ExprKind::Borrow(n, exclusive) = &arg.kind {
                        let ty = self.access(*n, Some(*exclusive));
                        if ty.is_some() && !self.loans.contains_key(n.text) {
                            self.loans.insert(n.text, (*exclusive, n.span));
                            acquired.push(n.text);
                        }
                        ty
                    } else {
                        self.infer(arg)
                    };
                    if let Some((_, ty)) = signature.and_then(|f| f.params.get(index)) {
                        self.require(arg.span, *ty, actual);
                    }
                }
                for local in acquired {
                    self.loans.remove(local);
                }
                signature.map(|f| f.result)
            }
            ExprKind::Binary(lhs, op, rhs) => {
                if op.text == "==" {
                    let left = self.infer(lhs);
                    let right = self.infer(rhs);
                    if left == Some(Type::Resource) {
                        self.error(
                            "E-TYPE-001",
                            op.span,
                            "Resource equality is undefined".into(),
                            "Compare scalar values",
                            None,
                        );
                    } else if let Some(expected) = left {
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
