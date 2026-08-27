//! Pseudo-instruction expansion for RISC-V assembly.

use crate::ast::*;
use crate::span::Span;
use rv_isa::Register;

#[derive(Clone, Debug, PartialEq)]
pub struct ConcreteInst {
    pub mnemonic: String,
    pub operands: Vec<Operand>,
    pub span: Span,
}

pub fn is_pseudo(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "nop"
            | "mv"
            | "not"
            | "neg"
            | "seqz"
            | "snez"
            | "sltz"
            | "sgtz"
            | "beqz"
            | "bnez"
            | "blez"
            | "bgez"
            | "bltz"
            | "bgtz"
            | "ble"
            | "bgt"
            | "bleu"
            | "bgtu"
            | "j"
            | "jr"
            | "ret"
            | "call"
            | "tail"
            | "li"
            | "la"
    )
}

pub fn expand_instruction(
    mnemonic: &str,
    operands: &[Operand],
    span: Span,
) -> Result<Vec<ConcreteInst>, String> {
    match mnemonic {
        "nop" => {
            if !operands.is_empty() {
                return Err("nop takes 0 operands".to_string());
            }
            Ok(vec![ConcreteInst {
                mnemonic: "addi".to_string(),
                operands: vec![
                    Operand::Reg(Register::ZERO),
                    Operand::Reg(Register::ZERO),
                    Operand::Imm(Expr::Number(0)),
                ],
                span,
            }])
        }

        "mv" => {
            if operands.len() != 2 {
                return Err("mv takes 2 operands: mv rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "addi".to_string(),
                operands: vec![rd, rs, Operand::Imm(Expr::Number(0))],
                span,
            }])
        }

        "not" => {
            if operands.len() != 2 {
                return Err("not takes 2 operands: not rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "xori".to_string(),
                operands: vec![rd, rs, Operand::Imm(Expr::Number(-1))],
                span,
            }])
        }

        "neg" => {
            if operands.len() != 2 {
                return Err("neg takes 2 operands: neg rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "sub".to_string(),
                operands: vec![rd, Operand::Reg(Register::ZERO), rs],
                span,
            }])
        }

        "seqz" => {
            if operands.len() != 2 {
                return Err("seqz takes 2 operands: seqz rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "sltiu".to_string(),
                operands: vec![rd, rs, Operand::Imm(Expr::Number(1))],
                span,
            }])
        }

        "snez" => {
            if operands.len() != 2 {
                return Err("snez takes 2 operands: snez rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "sltu".to_string(),
                operands: vec![rd, Operand::Reg(Register::ZERO), rs],
                span,
            }])
        }

        "sltz" => {
            if operands.len() != 2 {
                return Err("sltz takes 2 operands: sltz rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "slt".to_string(),
                operands: vec![rd, rs, Operand::Reg(Register::ZERO)],
                span,
            }])
        }

        "sgtz" => {
            if operands.len() != 2 {
                return Err("sgtz takes 2 operands: sgtz rd, rs".to_string());
            }
            let rd = operands[0].clone();
            let rs = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "slt".to_string(),
                operands: vec![rd, Operand::Reg(Register::ZERO), rs],
                span,
            }])
        }

        "beqz" => {
            if operands.len() != 2 {
                return Err("beqz takes 2 operands: beqz rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "beq".to_string(),
                operands: vec![rs, Operand::Reg(Register::ZERO), offset],
                span,
            }])
        }

        "bnez" => {
            if operands.len() != 2 {
                return Err("bnez takes 2 operands: bnez rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bne".to_string(),
                operands: vec![rs, Operand::Reg(Register::ZERO), offset],
                span,
            }])
        }

        "blez" => {
            if operands.len() != 2 {
                return Err("blez takes 2 operands: blez rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bge".to_string(),
                operands: vec![Operand::Reg(Register::ZERO), rs, offset],
                span,
            }])
        }

        "bgez" => {
            if operands.len() != 2 {
                return Err("bgez takes 2 operands: bgez rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bge".to_string(),
                operands: vec![rs, Operand::Reg(Register::ZERO), offset],
                span,
            }])
        }

        "bltz" => {
            if operands.len() != 2 {
                return Err("bltz takes 2 operands: bltz rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "blt".to_string(),
                operands: vec![rs, Operand::Reg(Register::ZERO), offset],
                span,
            }])
        }

        "bgtz" => {
            if operands.len() != 2 {
                return Err("bgtz takes 2 operands: bgtz rs, offset".to_string());
            }
            let rs = operands[0].clone();
            let offset = operands[1].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "blt".to_string(),
                operands: vec![Operand::Reg(Register::ZERO), rs, offset],
                span,
            }])
        }

        "ble" => {
            if operands.len() != 3 {
                return Err("ble takes 3 operands: ble rs1, rs2, offset".to_string());
            }
            let rs1 = operands[0].clone();
            let rs2 = operands[1].clone();
            let offset = operands[2].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bge".to_string(),
                operands: vec![rs2, rs1, offset],
                span,
            }])
        }

        "bgt" => {
            if operands.len() != 3 {
                return Err("bgt takes 3 operands: bgt rs1, rs2, offset".to_string());
            }
            let rs1 = operands[0].clone();
            let rs2 = operands[1].clone();
            let offset = operands[2].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "blt".to_string(),
                operands: vec![rs2, rs1, offset],
                span,
            }])
        }

        "bleu" => {
            if operands.len() != 3 {
                return Err("bleu takes 3 operands: bleu rs1, rs2, offset".to_string());
            }
            let rs1 = operands[0].clone();
            let rs2 = operands[1].clone();
            let offset = operands[2].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bgeu".to_string(),
                operands: vec![rs2, rs1, offset],
                span,
            }])
        }

        "bgtu" => {
            if operands.len() != 3 {
                return Err("bgtu takes 3 operands: bgtu rs1, rs2, offset".to_string());
            }
            let rs1 = operands[0].clone();
            let rs2 = operands[1].clone();
            let offset = operands[2].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "bltu".to_string(),
                operands: vec![rs2, rs1, offset],
                span,
            }])
        }

        "j" => {
            if operands.len() != 1 {
                return Err("j takes 1 operand: j offset".to_string());
            }
            let offset = operands[0].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "jal".to_string(),
                operands: vec![Operand::Reg(Register::ZERO), offset],
                span,
            }])
        }

        "jr" => {
            if operands.len() != 1 {
                return Err("jr takes 1 operand: jr rs".to_string());
            }
            let rs = operands[0].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "jalr".to_string(),
                operands: vec![
                    Operand::Reg(Register::ZERO),
                    rs,
                    Operand::Imm(Expr::Number(0)),
                ],
                span,
            }])
        }

        "ret" => {
            if !operands.is_empty() {
                return Err("ret takes 0 operands".to_string());
            }
            Ok(vec![ConcreteInst {
                mnemonic: "jalr".to_string(),
                operands: vec![
                    Operand::Reg(Register::ZERO),
                    Operand::Reg(Register::RA),
                    Operand::Imm(Expr::Number(0)),
                ],
                span,
            }])
        }

        "call" => {
            if operands.len() != 1 {
                return Err("call takes 1 operand: call symbol".to_string());
            }
            let target = operands[0].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "jal".to_string(),
                operands: vec![Operand::Reg(Register::RA), target],
                span,
            }])
        }

        "tail" => {
            if operands.len() != 1 {
                return Err("tail takes 1 operand: tail symbol".to_string());
            }
            let target = operands[0].clone();
            Ok(vec![ConcreteInst {
                mnemonic: "jal".to_string(),
                operands: vec![Operand::Reg(Register::ZERO), target],
                span,
            }])
        }

        "li" => {
            if operands.len() != 2 {
                return Err("li takes 2 operands: li rd, imm".to_string());
            }
            let rd = operands[0].clone();
            let imm_expr = match &operands[1] {
                Operand::Imm(e) => e,
                _ => return Err("li second operand must be an immediate expression".to_string()),
            };

            if let Some(val) = imm_expr.eval_constant() {
                if (-2048..=2047).contains(&val) {
                    Ok(vec![ConcreteInst {
                        mnemonic: "addi".to_string(),
                        operands: vec![
                            rd,
                            Operand::Reg(Register::ZERO),
                            Operand::Imm(Expr::Number(val)),
                        ],
                        span,
                    }])
                } else {
                    let v = val as u32;
                    let upper = ((v.wrapping_add(0x800)) >> 12) & 0xf_ffff;
                    let lower = ((v & 0xfff) as i32) << 20 >> 20;

                    if lower == 0 {
                        Ok(vec![ConcreteInst {
                            mnemonic: "lui".to_string(),
                            operands: vec![rd, Operand::Imm(Expr::Number(upper as i64))],
                            span,
                        }])
                    } else {
                        Ok(vec![
                            ConcreteInst {
                                mnemonic: "lui".to_string(),
                                operands: vec![
                                    rd.clone(),
                                    Operand::Imm(Expr::Number(upper as i64)),
                                ],
                                span,
                            },
                            ConcreteInst {
                                mnemonic: "addi".to_string(),
                                operands: vec![
                                    rd.clone(),
                                    rd,
                                    Operand::Imm(Expr::Number(lower as i64)),
                                ],
                                span,
                            },
                        ])
                    }
                }
            } else {
                Ok(vec![
                    ConcreteInst {
                        mnemonic: "lui".to_string(),
                        operands: vec![
                            rd.clone(),
                            Operand::Imm(Expr::Hi(Box::new(imm_expr.clone()))),
                        ],
                        span,
                    },
                    ConcreteInst {
                        mnemonic: "addi".to_string(),
                        operands: vec![
                            rd.clone(),
                            rd,
                            Operand::Imm(Expr::Lo(Box::new(imm_expr.clone()))),
                        ],
                        span,
                    },
                ])
            }
        }

        "la" => {
            if operands.len() != 2 {
                return Err("la takes 2 operands: la rd, symbol".to_string());
            }
            let rd = operands[0].clone();
            let symbol_expr = match &operands[1] {
                Operand::Imm(e) => e.clone(),
                _ => return Err("la second operand must be a symbol/address".to_string()),
            };

            Ok(vec![
                ConcreteInst {
                    mnemonic: "lui".to_string(),
                    operands: vec![
                        rd.clone(),
                        Operand::Imm(Expr::Hi(Box::new(symbol_expr.clone()))),
                    ],
                    span,
                },
                ConcreteInst {
                    mnemonic: "addi".to_string(),
                    operands: vec![
                        rd.clone(),
                        rd,
                        Operand::Imm(Expr::Lo(Box::new(symbol_expr))),
                    ],
                    span,
                },
            ])
        }

        _ => Ok(vec![ConcreteInst {
            mnemonic: mnemonic.to_string(),
            operands: operands.to_vec(),
            span,
        }]),
    }
}
