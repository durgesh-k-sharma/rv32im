//! Abstract Syntax Tree (AST) definitions for RISC-V assembly.

use crate::span::Span;
use rv_isa::Register;

#[derive(Clone, Debug, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(i64),
    Symbol(String),
    Hi(Box<Expr>),
    Lo(Box<Expr>),
    PcrelHi(Box<Expr>),
    PcrelLo(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

impl Expr {
    /// Attempt to evaluate a purely constant expression.
    pub fn eval_constant(&self) -> Option<i64> {
        match self {
            Expr::Number(n) => Some(*n),
            Expr::Symbol(_) => None,
            Expr::Hi(e) => e.eval_constant().map(|v| ((v as u32 + 0x800) >> 12) as i64),
            Expr::Lo(e) => e.eval_constant().map(|v| ((v as u32) & 0xfff) as i64),
            Expr::PcrelHi(_) | Expr::PcrelLo(_) => None,
            Expr::Binary { op, left, right } => {
                let l = left.eval_constant()?;
                let r = right.eval_constant()?;
                match op {
                    BinOp::Add => Some(l + r),
                    BinOp::Sub => Some(l - r),
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Reg(Register),
    Imm(Expr),
    Mem { offset: Expr, base: Register },
}

#[derive(Clone, Debug, PartialEq)]
pub enum DirectiveKind {
    Text,
    Data,
    Bss,
    Word(Vec<Expr>),
    Byte(Vec<Expr>),
    Half(Vec<Expr>),
    Asciz(String),
    Ascii(String),
    Globl(String),
    Align(u32),
    Equ { name: String, expr: Expr },
    Zero(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatementKind {
    Label(String),
    Directive(DirectiveKind),
    Instruction {
        mnemonic: String,
        operands: Vec<Operand>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}
