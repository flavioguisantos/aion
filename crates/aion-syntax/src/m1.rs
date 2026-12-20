//! Grammar 0.2 with experimental M3 checks. The baseline parser remains available as crate::parse.
use crate::{Diagnostic, Lexer, Node, Parser, Span, lexer::Kind};

const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I32,
    Bool,
    Resource,
    Shared,
    Exclusive,
}
impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::Bool => "bool",
            Self::Resource => "Resource",
            Self::Shared => "&Resource",
            Self::Exclusive => "&mut Resource",
        }
    }
}

#[derive(Debug)]
pub struct Module<'a> {
    pub name: Node<'a>,
    pub imports: Vec<(Node<'a>, Node<'a>)>,
    pub functions: Vec<Function<'a>>,
}

#[derive(Debug)]
pub struct Function<'a> {
    pub name: Node<'a>,
    pub public: bool,
    pub params: Vec<(Node<'a>, Type)>,
    pub result: Type,
    pub effects: Vec<Node<'a>>,
    pub statements: Vec<Statement<'a>>,
    pub exit: Exit<'a>,
}

#[derive(Debug)]
pub enum Statement<'a> {
    Reject {
        condition: Expr<'a>,
        code: Node<'a>,
    },
    Bind {
        name: Node<'a>,
        mutable: bool,
        annotation: Option<Type>,
        value: Expr<'a>,
    },
    Assign {
        name: Node<'a>,
        value: Expr<'a>,
    },
}

#[derive(Debug)]
pub enum Exit<'a> {
    Return(Expr<'a>),
    Branch {
        condition: Expr<'a>,
        yes: Box<Expr<'a>>,
        no: Box<Expr<'a>>,
    },
}

#[derive(Debug)]
pub struct Expr<'a> {
    pub span: Span,
    pub kind: ExprKind<'a>,
    height: usize,
}

#[derive(Debug)]
pub enum ExprKind<'a> {
    Integer(i32),
    Boolean(bool),
    Local(Node<'a>),
    Borrow(Node<'a>, bool),
    Call(Node<'a>, Vec<Expr<'a>>),
    Binary(Box<Expr<'a>>, Node<'a>, Box<Expr<'a>>),
}

type Parsed<T> = Result<T, Diagnostic>;

pub fn parse(source: &str) -> Parsed<Module<'_>> {
    let mut lexer = Lexer::new(source, true);
    let token = lexer.next()?;
    let mut p = Parser {
        lexer,
        token,
        errors: Vec::new(),
    };
    p.take("module")?;
    let name = p.atom(false)?;
    p.take(";")?;
    let mut imports = Vec::new();
    while p.eat("import")? {
        let package = p.atom(false)?;
        p.take(":")?;
        p.take(":")?;
        let symbol = p.local_name()?;
        p.take(";")?;
        imports.push((package, symbol));
    }
    let mut functions = vec![p.function()?];
    while p.token.kind != Kind::End {
        functions.push(p.function()?);
    }
    Ok(Module {
        name,
        imports,
        functions,
    })
}

impl<'a> Parser<'a> {
    fn eat(&mut self, text: &str) -> Parsed<bool> {
        if self.token.text != text {
            return Ok(false);
        }
        self.advance()?;
        Ok(true)
    }

    fn local_name(&mut self) -> Parsed<Node<'a>> {
        if matches!(self.token.text, "true" | "false") {
            return Err(self.expected("a local name other than true or false"));
        }
        self.atom(false)
    }

    fn ty(&mut self) -> Parsed<Type> {
        if self.eat("i32")? {
            Ok(Type::I32)
        } else if self.eat("bool")? {
            Ok(Type::Bool)
        } else if self.eat("Resource")? {
            Ok(Type::Resource)
        } else {
            Err(self.expected("i32, bool or Resource"))
        }
    }

    fn function(&mut self) -> Parsed<Function<'a>> {
        let public = self.eat("pub")?;
        self.take("fn")?;
        let name = self.local_name()?;
        self.take("(")?;
        let mut params = Vec::new();
        if !self.eat(")")? {
            loop {
                let param = self.local_name()?;
                self.take(":")?;
                let ty = if self.eat("&")? {
                    let exclusive = self.eat("mut")?;
                    self.take("Resource")?;
                    if exclusive {
                        Type::Exclusive
                    } else {
                        Type::Shared
                    }
                } else {
                    self.ty()?
                };
                params.push((param, ty));
                if !self.eat(",")? {
                    break;
                }
            }
            self.take(")")?;
        }
        self.take("->")?;
        let result = self.ty()?;
        let mut effects: Vec<Node<'a>> = Vec::new();
        if self.eat("effects")? {
            self.take("[")?;
            if self.token.text != "]" {
                loop {
                    if !matches!(
                        self.token.text,
                        "network" | "filesystem" | "environment" | "process" | "clock" | "random"
                    ) || effects.iter().any(|e| e.text == self.token.text)
                    {
                        return Err(self.expected("a known effect not already listed"));
                    }
                    effects.push(self.atom(false)?);
                    if !self.eat(",")? {
                        break;
                    }
                }
            }
            self.take("]")?;
        }
        self.take("{")?;
        let mut statements = Vec::new();
        let exit = loop {
            if self.eat("return")? {
                let value = self.expression(0, 0)?;
                self.take(";")?;
                break Exit::Return(value);
            }
            let is_let = self.eat("let")?;
            let first = self.local_name()?;
            if !is_let && self.eat("=")? {
                let value = self.expression(0, 0)?;
                statements.push(Statement::Assign { name: first, value });
            } else if !is_let && first.text == "reject" {
                let condition = self.expression(0, 0)?;
                self.take("with")?;
                let code = self.atom(false)?;
                if code.text.len() > 48
                    || !code.text.as_bytes()[0].is_ascii_uppercase()
                    || !code
                        .text
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                {
                    return Err(Diagnostic {
                        code: "E-PARSE-003",
                        span: code.span,
                        related: None,
                        message: "Invalid rejection code".into(),
                        suggestion: "Use an uppercase identifier of up to 48 characters".into(),
                    });
                }
                statements.push(Statement::Reject { condition, code });
            } else if !is_let && first.text == "if" {
                let condition = self.expression(0, 0)?;
                let yes = self.return_block()?;
                self.take("else")?;
                let no = self.return_block()?;
                break Exit::Branch {
                    condition,
                    yes: Box::new(yes),
                    no: Box::new(no),
                };
            } else {
                let name = if is_let {
                    first
                } else if first.text == "var" {
                    self.local_name()?
                } else {
                    return Err(self.expected("="));
                };
                let annotation = if self.eat(":")? {
                    Some(self.ty()?)
                } else {
                    None
                };
                self.take("=")?;
                let value = self.expression(0, 0)?;
                statements.push(Statement::Bind {
                    name,
                    mutable: !is_let,
                    annotation,
                    value,
                });
            }
            self.take(";")?;
        };
        self.take("}")?;
        Ok(Function {
            name,
            public,
            params,
            result,
            effects,
            statements,
            exit,
        })
    }

    fn return_block(&mut self) -> Parsed<Expr<'a>> {
        self.take("{")?;
        self.take("return")?;
        let value = self.expression(0, 0)?;
        self.take(";")?;
        self.take("}")?;
        Ok(value)
    }

    fn depth_error(&self) -> Diagnostic {
        Diagnostic {
            code: "E-PARSE-002",
            span: self.token.span,
            related: None,
            message: "Expression depth exceeds 32".into(),
            suggestion: "Split the expression into local bindings".into(),
        }
    }

    // Bound both recursive parsing and the resulting tree (including long left chains).
    fn expression(&mut self, min: u8, depth: usize) -> Parsed<Expr<'a>> {
        if depth >= MAX_DEPTH {
            return Err(self.depth_error());
        }
        let start = self.token.span.start;
        let mut lhs = if self.eat("(")? {
            let mut value = self.expression(0, depth + 1)?;
            value.span = Span {
                start,
                end: self.take(")")?.end,
            };
            value
        } else {
            let is_integer = self.token.kind == Kind::Int;
            let node = self.atom(true)?;
            let mut span = node.span;
            let mut height = 1;
            let kind = if is_integer {
                ExprKind::Integer(node.text.parse().expect("lexer validated i32"))
            } else if matches!(node.text, "true" | "false") {
                ExprKind::Boolean(node.text == "true")
            } else if self.eat("(")? {
                let mut args = Vec::new();
                if self.token.text != ")" {
                    loop {
                        let arg = if self.token.text == "&" {
                            let start = self.take("&")?.start;
                            let exclusive = self.eat("mut")?;
                            let local = self.local_name()?;
                            Expr {
                                span: Span {
                                    start,
                                    end: local.span.end,
                                },
                                kind: ExprKind::Borrow(local, exclusive),
                                height: 1,
                            }
                        } else {
                            self.expression(0, depth + 1)?
                        };
                        height = height.max(arg.height + 1);
                        args.push(arg);
                        if !self.eat(",")? {
                            break;
                        }
                    }
                }
                span.end = self.take(")")?.end;
                ExprKind::Call(node, args)
            } else {
                ExprKind::Local(node)
            };
            if height > MAX_DEPTH {
                return Err(self.depth_error());
            }
            Expr { span, kind, height }
        };
        loop {
            let precedence = match self.token.text {
                "==" => 1,
                "<" => 2,
                "+" | "-" => 3,
                "*" => 4,
                _ => break,
            };
            if precedence < min {
                break;
            }
            let t = self.advance()?;
            let op = Node {
                text: t.text,
                span: t.span,
            };
            let rhs = self.expression(precedence + 1, depth + 1)?;
            let height = 1 + lhs.height.max(rhs.height);
            if height > MAX_DEPTH {
                return Err(self.depth_error());
            }
            lhs = Expr {
                span: Span {
                    start,
                    end: rhs.span.end,
                },
                kind: ExprKind::Binary(Box::new(lhs), op, Box::new(rhs)),
                height,
            };
        }
        Ok(lhs)
    }
}
