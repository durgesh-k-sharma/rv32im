//! Lexer and token definitions for RISC-V assembly.

use crate::span::Span;
use rv_isa::Register;

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Register(Register),
    Directive(String),
    Integer(i64),
    StringLiteral(String),
    Modifier(String), // %hi, %lo, %pcrel_hi, %pcrel_lo
    Colon,            // :
    Comma,            // ,
    LParen,           // (
    RParen,           // )
    Plus,             // +
    Minus,            // -
    Equal,            // =
    Newline,          // \n or ;
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct LexerError {
    pub message: String,
    pub span: Span,
}

pub struct Lexer<'a> {
    source: &'a str,
    chars: Vec<(usize, char)>,
    cursor: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        let chars: Vec<(usize, char)> = source.char_indices().collect();
        Self {
            source,
            chars,
            cursor: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.cursor).map(|(_, c)| *c)
    }

    fn peek_offset(&self, offset: usize) -> Option<char> {
        self.chars.get(self.cursor + offset).map(|(_, c)| *c)
    }

    fn current_pos(&self) -> usize {
        self.chars
            .get(self.cursor)
            .map(|(idx, _)| *idx)
            .unwrap_or(self.source.len())
    }

    fn advance(&mut self) -> Option<char> {
        if self.cursor < self.chars.len() {
            let c = self.chars[self.cursor].1;
            self.cursor += 1;
            Some(c)
        } else {
            None
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Vec<LexerError>> {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        while let Some(c) = self.peek() {
            let start = self.current_pos();

            if c == ' ' || c == '\t' || c == '\r' {
                self.advance();
                continue;
            }

            if c == '\n' || c == ';' {
                self.advance();
                // Collapse consecutive newlines
                if let Some(Token {
                    kind: TokenKind::Newline,
                    ..
                }) = tokens.last()
                {
                    continue;
                }
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    span: Span::new(start, start + 1),
                });
                continue;
            }

            // Comments: # or //
            if c == '#' || (c == '/' && self.peek_offset(1) == Some('/')) {
                while let Some(ch) = self.peek() {
                    if ch == '\n' {
                        break;
                    }
                    self.advance();
                }
                continue;
            }

            // Punctuation
            if c == ':' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Colon,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == ',' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Comma,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == '(' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == ')' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == '+' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Plus,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == '-' {
                // If followed immediately by a digit, parse as negative integer
                if let Some(next) = self.peek_offset(1) {
                    if next.is_ascii_digit() {
                        self.advance(); // consume '-'
                        match self.lex_number(true, start) {
                            Ok(token) => tokens.push(token),
                            Err(e) => errors.push(e),
                        }
                        continue;
                    }
                }
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Minus,
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == '=' {
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Equal,
                    span: Span::new(start, start + 1),
                });
                continue;
            }

            // Relocation / Modifiers: %hi, %lo, %pcrel_hi, %pcrel_lo
            if c == '%' {
                self.advance();
                let mod_start = self.current_pos();
                while let Some(ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let end = self.current_pos();
                let name = &self.source[mod_start..end];
                tokens.push(Token {
                    kind: TokenKind::Modifier(name.to_string()),
                    span: Span::new(start, end),
                });
                continue;
            }

            // Directives starting with '.'
            if c == '.' {
                self.advance();
                let dir_start = self.current_pos();
                while let Some(ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let end = self.current_pos();
                let name = &self.source[dir_start..end];
                tokens.push(Token {
                    kind: TokenKind::Directive(name.to_string()),
                    span: Span::new(start, end),
                });
                continue;
            }

            // String literals
            if c == '"' {
                match self.lex_string(start) {
                    Ok(tok) => tokens.push(tok),
                    Err(e) => errors.push(e),
                }
                continue;
            }

            // Character literals
            if c == '\'' {
                match self.lex_char(start) {
                    Ok(tok) => tokens.push(tok),
                    Err(e) => errors.push(e),
                }
                continue;
            }

            // Number literals (hex, bin, oct, dec)
            if c.is_ascii_digit() {
                match self.lex_number(false, start) {
                    Ok(tok) => tokens.push(tok),
                    Err(e) => errors.push(e),
                }
                continue;
            }

            // Identifiers / Registers
            if c.is_alphabetic() || c == '_' || c == '$' {
                let id_start = self.current_pos();
                while let Some(ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '.' || ch == '$' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let end = self.current_pos();
                let text = &self.source[id_start..end];

                // Check if it matches a register
                if let Ok(reg) = text.parse::<Register>() {
                    tokens.push(Token {
                        kind: TokenKind::Register(reg),
                        span: Span::new(start, end),
                    });
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Ident(text.to_string()),
                        span: Span::new(start, end),
                    });
                }
                continue;
            }

            // Unrecognized character
            self.advance();
            errors.push(LexerError {
                message: format!("unexpected character: '{}'", c),
                span: Span::new(start, start + 1),
            });
        }

        let eof_pos = self.source.len();
        tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(eof_pos, eof_pos),
        });

        if errors.is_empty() {
            Ok(tokens)
        } else {
            Err(errors)
        }
    }

    fn lex_number(&mut self, is_negative: bool, start: usize) -> Result<Token, LexerError> {
        let num_start = self.current_pos();
        if self.peek() == Some('0') {
            match self.peek_offset(1) {
                Some('x') | Some('X') => {
                    self.advance(); // '0'
                    self.advance(); // 'x'
                    let hex_start = self.current_pos();
                    while let Some(c) = self.peek() {
                        if c.is_ascii_hexdigit() || c == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let end = self.current_pos();
                    let hex_str: String = self.source[hex_start..end]
                        .chars()
                        .filter(|c| *c != '_')
                        .collect();
                    let val = u64::from_str_radix(&hex_str, 16).map_err(|_| LexerError {
                        message: format!("invalid hex literal '0x{}'", hex_str),
                        span: Span::new(start, end),
                    })?;
                    let signed_val = if is_negative {
                        -(val as i64)
                    } else {
                        val as i64
                    };
                    return Ok(Token {
                        kind: TokenKind::Integer(signed_val),
                        span: Span::new(start, end),
                    });
                }
                Some('b') | Some('B') => {
                    self.advance(); // '0'
                    self.advance(); // 'b'
                    let bin_start = self.current_pos();
                    while let Some(c) = self.peek() {
                        if c == '0' || c == '1' || c == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let end = self.current_pos();
                    let bin_str: String = self.source[bin_start..end]
                        .chars()
                        .filter(|c| *c != '_')
                        .collect();
                    let val = u64::from_str_radix(&bin_str, 2).map_err(|_| LexerError {
                        message: format!("invalid binary literal '0b{}'", bin_str),
                        span: Span::new(start, end),
                    })?;
                    let signed_val = if is_negative {
                        -(val as i64)
                    } else {
                        val as i64
                    };
                    return Ok(Token {
                        kind: TokenKind::Integer(signed_val),
                        span: Span::new(start, end),
                    });
                }
                Some('o') | Some('O') => {
                    self.advance(); // '0'
                    self.advance(); // 'o'
                    let oct_start = self.current_pos();
                    while let Some(c) = self.peek() {
                        if ('0'..='7').contains(&c) || c == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let end = self.current_pos();
                    let oct_str: String = self.source[oct_start..end]
                        .chars()
                        .filter(|c| *c != '_')
                        .collect();
                    let val = u64::from_str_radix(&oct_str, 8).map_err(|_| LexerError {
                        message: format!("invalid octal literal '0o{}'", oct_str),
                        span: Span::new(start, end),
                    })?;
                    let signed_val = if is_negative {
                        -(val as i64)
                    } else {
                        val as i64
                    };
                    return Ok(Token {
                        kind: TokenKind::Integer(signed_val),
                        span: Span::new(start, end),
                    });
                }
                _ => {}
            }
        }

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                self.advance();
            } else {
                break;
            }
        }
        let end = self.current_pos();
        let dec_str: String = self.source[num_start..end]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let val = dec_str.parse::<u64>().map_err(|_| LexerError {
            message: format!("invalid decimal integer '{}'", dec_str),
            span: Span::new(start, end),
        })?;
        let signed_val = if is_negative {
            -(val as i64)
        } else {
            val as i64
        };
        Ok(Token {
            kind: TokenKind::Integer(signed_val),
            span: Span::new(start, end),
        })
    }

    fn lex_string(&mut self, start: usize) -> Result<Token, LexerError> {
        self.advance(); // consume opening '"'
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                let end = self.current_pos();
                return Ok(Token {
                    kind: TokenKind::StringLiteral(s),
                    span: Span::new(start, end),
                });
            }
            if c == '\\' {
                self.advance();
                match self.advance() {
                    Some('n') => s.push('\n'),
                    Some('r') => s.push('\r'),
                    Some('t') => s.push('\t'),
                    Some('\\') => s.push('\\'),
                    Some('"') => s.push('"'),
                    Some('0') => s.push('\0'),
                    Some(other) => s.push(other),
                    None => {
                        return Err(LexerError {
                            message: "unexpected end of file in string escape sequence".to_string(),
                            span: Span::new(start, self.current_pos()),
                        });
                    }
                }
            } else {
                s.push(c);
                self.advance();
            }
        }
        Err(LexerError {
            message: "unterminated string literal".to_string(),
            span: Span::new(start, self.current_pos()),
        })
    }

    fn lex_char(&mut self, start: usize) -> Result<Token, LexerError> {
        self.advance(); // consume opening '\''
        let ch = match self.advance() {
            Some('\\') => match self.advance() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some('\\') => '\\',
                Some('\'') => '\'',
                Some('0') => '\0',
                Some(other) => other,
                None => {
                    return Err(LexerError {
                        message: "unexpected end of file in character escape sequence".to_string(),
                        span: Span::new(start, self.current_pos()),
                    });
                }
            },
            Some(c) => c,
            None => {
                return Err(LexerError {
                    message: "unterminated character literal".to_string(),
                    span: Span::new(start, self.current_pos()),
                });
            }
        };

        if self.advance() != Some('\'') {
            return Err(LexerError {
                message: "unclosed character literal".to_string(),
                span: Span::new(start, self.current_pos()),
            });
        }

        let end = self.current_pos();
        Ok(Token {
            kind: TokenKind::Integer(ch as i64),
            span: Span::new(start, end),
        })
    }
}
