use super::{Diagnostic, Position, Span};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Ident,
    Int,
    Symbol,
    End,
}

pub(super) struct Token<'a> {
    pub kind: Kind,
    pub text: &'a str,
    pub span: Span,
}

pub(super) struct Lexer<'a> {
    rest: &'a str,
    pos: Position,
    extended: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(rest: &'a str, extended: bool) -> Self {
        Self {
            rest,
            extended,
            pos: Position { line: 1, column: 1 },
        }
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.rest = &self.rest[c.len_utf8()..];
        if c == '\r' || c == '\n' {
            if c == '\r' {
                self.rest = self.rest.strip_prefix('\n').unwrap_or(self.rest);
            }
            self.pos.line += 1;
            self.pos.column = 1;
        } else {
            self.pos.column += 1;
        }
        Some(c)
    }
    pub fn next(&mut self) -> Result<Token<'a>, Diagnostic> {
        loop {
            if self.rest.starts_with("//") {
                while !matches!(self.bump(), None | Some('\n' | '\r')) {}
            } else if self.rest.starts_with([' ', '\t', '\n', '\r']) {
                self.bump();
            } else {
                break;
            }
        }
        let start = self.pos;
        let input = self.rest;
        let kind = match self.bump() {
            None => Kind::End,
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                while self
                    .rest
                    .starts_with(|x: char| x.is_ascii_alphanumeric() || x == '_')
                {
                    self.bump();
                }
                match &input[..input.len() - self.rest.len()] {
                    "module" | "pub" | "fn" | "let" | "return" | "i32" => Kind::Symbol,
                    _ => Kind::Ident,
                }
            }
            Some('0'..='9') => {
                while self.rest.starts_with(|x: char| x.is_ascii_digit()) {
                    self.bump();
                }
                if input[..input.len() - self.rest.len()]
                    .parse::<i32>()
                    .is_err()
                {
                    return Err(Diagnostic {
                        code: "E-LEX-002",
                        related: None,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                        message: "Integer exceeds i32".into(),
                        suggestion: "Use a value between 0 and 2147483647".into(),
                    });
                }
                Kind::Int
            }
            Some('-') if self.rest.starts_with('>') => {
                self.bump();
                Kind::Symbol
            }
            Some('=') if self.extended && self.rest.starts_with('=') => {
                self.bump();
                Kind::Symbol
            }
            Some(':' | ',' | '+' | '-' | '*' | '<' | '&' | '[' | ']') if self.extended => {
                Kind::Symbol
            }
            Some('(' | ')' | '{' | '}' | '=' | ';') => Kind::Symbol,
            _ => {
                return Err(Diagnostic {
                    code: "E-LEX-001",
                    related: None,
                    span: Span {
                        start,
                        end: self.pos,
                    },
                    message: "Unsupported character".into(),
                    suggestion: "Use ASCII identifiers and supported punctuation".into(),
                });
            }
        };
        Ok(Token {
            kind,
            text: &input[..input.len() - self.rest.len()],
            span: Span {
                start,
                end: self.pos,
            },
        })
    }
}
