//! Single-file AION frontend. No I/O or execution.
mod lexer;
pub mod m1;
mod semantics;
use lexer::{Kind, Lexer, Token};
pub use semantics::{check, check_module, check_with_dependencies};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub span: Span,
    pub related: Option<Box<Span>>,
    pub message: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node<'a> {
    pub text: &'a str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Binding<'a> {
    pub name: Node<'a>,
    pub value: Node<'a>,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Program<'a> {
    pub module: Node<'a>,
    pub function: Node<'a>,
    pub bindings: Vec<Binding<'a>>,
    pub result: Node<'a>,
    pub span: Span,
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    token: Token<'a>,
    errors: Vec<Diagnostic>,
}

impl<'a> Parser<'a> {
    fn advance(&mut self) -> Result<Token<'a>, Diagnostic> {
        Ok(std::mem::replace(&mut self.token, self.lexer.next()?))
    }
    fn expected(&self, what: &str) -> Diagnostic {
        Diagnostic {
            code: "E-PARSE-001",
            span: self.token.span,
            related: None,
            message: format!("Expected {what}"),
            suggestion: format!("Provide {what} here"),
        }
    }
    fn take(&mut self, text: &str) -> Result<Span, Diagnostic> {
        if self.token.text != text {
            return Err(self.expected(text));
        }
        Ok(self.advance()?.span)
    }
    fn atom(&mut self, allow_int: bool) -> Result<Node<'a>, Diagnostic> {
        match self.token.kind {
            Kind::Ident => (),
            Kind::Int if allow_int => (),
            _ => {
                return Err(self.expected(if allow_int {
                    "an identifier or integer"
                } else {
                    "an identifier"
                }));
            }
        }
        let t = self.advance()?;
        Ok(Node {
            text: t.text,
            span: t.span,
        })
    }
    // Recover only at an unambiguous statement boundary. The caller always
    // consumes the following keyword or brace before attempting recovery again.
    fn terminator(&mut self) -> Result<Position, Diagnostic> {
        if matches!(self.token.text, "let" | "return" | "}") && self.errors.len() < 16 {
            self.errors.push(self.expected(";"));
            return Ok(self.token.span.start);
        }
        Ok(self.take(";")?.end)
    }
    fn program(&mut self) -> Result<Program<'a>, Diagnostic> {
        let start = self.take("module")?.start;
        let module = self.atom(false)?;
        self.take(";")?;
        self.take("pub")?;
        self.take("fn")?;
        let function = self.atom(false)?;
        for token in ["(", ")", "->", "i32", "{"] {
            self.take(token)?;
        }
        let mut bindings = Vec::new();
        while self.token.text == "let" {
            let start = self.take("let")?.start;
            let name = self.atom(false)?;
            self.take("=")?;
            let value = self.atom(true)?;
            let end = self.terminator()?;
            bindings.push(Binding {
                name,
                value,
                span: Span { start, end },
            });
        }
        self.take("return")?;
        let result = self.atom(true)?;
        self.terminator()?;
        let end = self.take("}")?.end;
        if self.token.kind != Kind::End {
            return Err(self.expected("end of file"));
        }
        Ok(Program {
            module,
            function,
            bindings,
            result,
            span: Span { start, end },
        })
    }
}

pub fn parse(source: &str) -> Result<Program<'_>, Vec<Diagnostic>> {
    let mut lexer = Lexer::new(source, false);
    let token = lexer.next().map_err(|e| vec![e])?;
    let mut parser = Parser {
        lexer,
        token,
        errors: Vec::new(),
    };
    match parser.program() {
        Ok(ast) if parser.errors.is_empty() => return Ok(ast),
        Ok(_) => (),
        Err(e) => parser.errors.push(e),
    }
    Err(parser.errors)
}
