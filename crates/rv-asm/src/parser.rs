//! Parser for RISC-V assembly source.

use crate::ast::*;
use crate::span::Span;
use crate::token::{Token, TokenKind};

#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

pub struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
    errors: Vec<ParseError>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            cursor: 0,
            errors: Vec::new(),
        }
    }

    fn peek(&self) -> &Token {
        if self.cursor < self.tokens.len() {
            &self.tokens[self.cursor]
        } else {
            self.tokens.last().unwrap()
        }
    }

    fn peek_offset(&self, offset: usize) -> &Token {
        let idx = (self.cursor + offset).min(self.tokens.len().saturating_sub(1));
        &self.tokens[idx]
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.cursor < self.tokens.len() {
            self.cursor += 1;
        }
        tok
    }

    fn match_token(&mut self, expected: &TokenKind) -> bool {
        if &self.peek().kind == expected {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_token(&mut self, expected: TokenKind) -> Result<Token, ParseError> {
        let tok = self.peek().clone();
        if tok.kind == expected {
            Ok(self.advance())
        } else {
            Err(ParseError {
                message: format!("expected {:?}, found {:?}", expected, tok.kind),
                span: tok.span,
            })
        }
    }

    fn skip_newlines(&mut self) {
        while self.peek().kind == TokenKind::Newline {
            self.advance();
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>, Vec<ParseError>> {
        let mut statements = Vec::new();

        self.skip_newlines();
        while self.peek().kind != TokenKind::Eof {
            match self.parse_statement() {
                Ok(Some(stmt)) => {
                    statements.push(stmt);
                }
                Ok(None) => {}
                Err(err) => {
                    self.errors.push(err);
                    while self.peek().kind != TokenKind::Newline
                        && self.peek().kind != TokenKind::Eof
                    {
                        self.advance();
                    }
                }
            }
            self.skip_newlines();
        }

        if self.errors.is_empty() {
            Ok(statements)
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    fn parse_statement(&mut self) -> Result<Option<Statement>, ParseError> {
        let tok = self.peek().clone();

        if let TokenKind::Directive(ref name) = tok.kind {
            let stmt = self.parse_directive(name.clone(), tok.span)?;
            return Ok(Some(stmt));
        }

        if let TokenKind::Ident(ref name) = tok.kind {
            let next_tok = self.peek_offset(1);
            if next_tok.kind == TokenKind::Colon {
                let name = name.clone();
                let start_span = tok.span;
                self.advance();
                let colon_tok = self.advance();
                return Ok(Some(Statement {
                    kind: StatementKind::Label(name),
                    span: start_span.merge(colon_tok.span),
                }));
            } else if next_tok.kind == TokenKind::Equal {
                let name = name.clone();
                let start_span = tok.span;
                self.advance();
                self.advance();
                let expr = self.parse_expr()?;
                return Ok(Some(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Equ { name, expr }),
                    span: start_span,
                }));
            }
        }

        if let TokenKind::Ident(ref mnemonic) = tok.kind {
            let mnemonic = mnemonic.clone();
            let start_span = tok.span;
            self.advance();

            let operands = self.parse_operands()?;
            let end_span = operands
                .last()
                .map(|_| self.peek().span)
                .unwrap_or(start_span);
            return Ok(Some(Statement {
                kind: StatementKind::Instruction { mnemonic, operands },
                span: start_span.merge(end_span),
            }));
        }

        Err(ParseError {
            message: format!("unexpected token in statement: {:?}", tok.kind),
            span: tok.span,
        })
    }

    fn parse_directive(&mut self, name: String, start_span: Span) -> Result<Statement, ParseError> {
        self.advance();

        match name.as_str() {
            "text" => Ok(Statement {
                kind: StatementKind::Directive(DirectiveKind::Text),
                span: start_span,
            }),
            "data" => Ok(Statement {
                kind: StatementKind::Directive(DirectiveKind::Data),
                span: start_span,
            }),
            "bss" => Ok(Statement {
                kind: StatementKind::Directive(DirectiveKind::Bss),
                span: start_span,
            }),
            "globl" | "global" => {
                let sym_tok = self.expect_ident()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Globl(sym_tok)),
                    span: start_span,
                })
            }
            "align" => {
                let expr = self.parse_expr()?;
                let align_val = expr.eval_constant().ok_or_else(|| ParseError {
                    message: "alignment must be a constant integer".to_string(),
                    span: start_span,
                })?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Align(align_val as u32)),
                    span: start_span,
                })
            }
            "word" => {
                let exprs = self.parse_expr_list()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Word(exprs)),
                    span: start_span,
                })
            }
            "byte" => {
                let exprs = self.parse_expr_list()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Byte(exprs)),
                    span: start_span,
                })
            }
            "half" => {
                let exprs = self.parse_expr_list()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Half(exprs)),
                    span: start_span,
                })
            }
            "asciz" | "string" => {
                let s = self.expect_string()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Asciz(s)),
                    span: start_span,
                })
            }
            "ascii" => {
                let s = self.expect_string()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Ascii(s)),
                    span: start_span,
                })
            }
            "equ" | "eqv" | "set" => {
                let sym_name = self.expect_ident()?;
                self.expect_token(TokenKind::Comma)?;
                let expr = self.parse_expr()?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Equ {
                        name: sym_name,
                        expr,
                    }),
                    span: start_span,
                })
            }
            "zero" | "space" => {
                let expr = self.parse_expr()?;
                let size = expr.eval_constant().ok_or_else(|| ParseError {
                    message: "size must be a constant integer".to_string(),
                    span: start_span,
                })?;
                Ok(Statement {
                    kind: StatementKind::Directive(DirectiveKind::Zero(size as usize)),
                    span: start_span,
                })
            }
            _ => Err(ParseError {
                message: format!("unknown directive .{}\x22", name),
                span: start_span,
            }),
        }
    }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        let tok = self.peek().clone();
        if let TokenKind::Ident(s) = tok.kind {
            self.advance();
            Ok(s)
        } else {
            Err(ParseError {
                message: format!("expected identifier, found {:?}", tok.kind),
                span: tok.span,
            })
        }
    }

    fn expect_string(&mut self) -> Result<String, ParseError> {
        let tok = self.peek().clone();
        if let TokenKind::StringLiteral(s) = tok.kind {
            self.advance();
            Ok(s)
        } else {
            Err(ParseError {
                message: format!("expected string literal, found {:?}", tok.kind),
                span: tok.span,
            })
        }
    }

    fn parse_expr_list(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut exprs = Vec::new();
        exprs.push(self.parse_expr()?);
        while self.match_token(&TokenKind::Comma) {
            exprs.push(self.parse_expr()?);
        }
        Ok(exprs)
    }

    fn parse_operands(&mut self) -> Result<Vec<Operand>, ParseError> {
        let mut operands = Vec::new();

        if self.peek().kind == TokenKind::Newline || self.peek().kind == TokenKind::Eof {
            return Ok(operands);
        }

        operands.push(self.parse_operand()?);
        while self.match_token(&TokenKind::Comma) {
            operands.push(self.parse_operand()?);
        }

        Ok(operands)
    }

    fn parse_operand(&mut self) -> Result<Operand, ParseError> {
        let tok = self.peek().clone();

        if let TokenKind::Register(reg) = tok.kind {
            self.advance();
            return Ok(Operand::Reg(reg));
        }

        if tok.kind == TokenKind::LParen {
            self.advance();
            let reg_tok = self.advance();
            if let TokenKind::Register(base) = reg_tok.kind {
                self.expect_token(TokenKind::RParen)?;
                return Ok(Operand::Mem {
                    offset: Expr::Number(0),
                    base,
                });
            } else {
                return Err(ParseError {
                    message: format!(
                        "expected base register inside \x27()\x27, found {:?}",
                        reg_tok.kind
                    ),
                    span: reg_tok.span,
                });
            }
        }

        let expr = self.parse_expr()?;

        if self.peek().kind == TokenKind::LParen {
            self.advance();
            let reg_tok = self.advance();
            if let TokenKind::Register(base) = reg_tok.kind {
                self.expect_token(TokenKind::RParen)?;
                return Ok(Operand::Mem { offset: expr, base });
            } else {
                return Err(ParseError {
                    message: format!(
                        "expected base register inside \x27()\x27, found {:?}",
                        reg_tok.kind
                    ),
                    span: reg_tok.span,
                });
            }
        }

        Ok(Operand::Imm(expr))
    }

    pub fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_primary_expr()?;

        while self.peek().kind == TokenKind::Plus || self.peek().kind == TokenKind::Minus {
            let op_tok = self.advance();
            let right = self.parse_primary_expr()?;
            let op = match op_tok.kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => unreachable!(),
            };
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_primary_expr(&mut self) -> Result<Expr, ParseError> {
        let tok = self.peek().clone();

        match tok.kind {
            TokenKind::Integer(val) => {
                self.advance();
                Ok(Expr::Number(val))
            }
            TokenKind::Ident(ref name) => {
                let name = name.clone();
                self.advance();
                Ok(Expr::Symbol(name))
            }
            TokenKind::Modifier(ref name) => {
                let name = name.clone();
                self.advance();
                self.expect_token(TokenKind::LParen)?;
                let inner = self.parse_expr()?;
                self.expect_token(TokenKind::RParen)?;
                match name.as_str() {
                    "hi" => Ok(Expr::Hi(Box::new(inner))),
                    "lo" => Ok(Expr::Lo(Box::new(inner))),
                    "pcrel_hi" => Ok(Expr::PcrelHi(Box::new(inner))),
                    "pcrel_lo" => Ok(Expr::PcrelLo(Box::new(inner))),
                    _ => Err(ParseError {
                        message: format!("unknown modifier %{}\x22", name),
                        span: tok.span,
                    }),
                }
            }
            _ => Err(ParseError {
                message: format!("expected expression, found {:?}", tok.kind),
                span: tok.span,
            }),
        }
    }
}
