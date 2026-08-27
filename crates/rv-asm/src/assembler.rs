//! Two-pass RISC-V 32-bit assembler and ELF generator.

use crate::ast::*;
use crate::diagnostic::{AsmDiagnostic, DiagnosticLevel, DiagnosticReporter};
use crate::elf::{ElfBuilder, ElfSection};
use crate::parser::Parser;
use crate::pseudo::{expand_instruction, ConcreteInst};
use crate::span::Span;
use crate::symbol::{SectionKind, Symbol, SymbolTable};
use crate::token::Lexer;
use rv_isa::{encode, Instruction, Register};

pub struct AssemblerConfig {
    pub text_base: u32,
    pub data_base: u32,
    pub bss_base: u32,
}

impl Default for AssemblerConfig {
    fn default() -> Self {
        Self {
            text_base: 0x0040_0000,
            data_base: 0x0080_0000,
            bss_base: 0x0084_0000,
        }
    }
}

pub struct Assembler {
    config: AssemblerConfig,
    diagnostics: Vec<AsmDiagnostic>,
}

#[derive(Clone, Debug)]
enum AssemblyItem {
    Label(String, Span),
    Instruction(ConcreteInst),
    Directive(DirectiveKind, Span),
}

impl Assembler {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Error)
    }

    pub fn diagnostics(&self) -> &[AsmDiagnostic] {
        &self.diagnostics
    }

    pub fn new(config: AssemblerConfig) -> Self {
        Self {
            config,
            diagnostics: Vec::new(),
        }
    }

    pub fn assemble(&mut self, file_name: &str, source: &str) -> Result<Vec<u8>, String> {
        let mut lexer = Lexer::new(source);
        let tokens = match lexer.tokenize() {
            Ok(tokens) => tokens,
            Err(lex_errors) => {
                for err in lex_errors {
                    self.diagnostics
                        .push(AsmDiagnostic::error(err.message, err.span));
                }
                let reporter = DiagnosticReporter::new(file_name, source);
                return Err(reporter.render(&self.diagnostics));
            }
        };

        let mut parser = Parser::new(tokens);
        let statements = match parser.parse() {
            Ok(stmts) => stmts,
            Err(parse_errors) => {
                for err in parse_errors {
                    self.diagnostics
                        .push(AsmDiagnostic::error(err.message, err.span));
                }
                let reporter = DiagnosticReporter::new(file_name, source);
                return Err(reporter.render(&self.diagnostics));
            }
        };

        let mut items = Vec::new();
        for stmt in statements {
            match stmt.kind {
                StatementKind::Label(name) => {
                    items.push(AssemblyItem::Label(name, stmt.span));
                }
                StatementKind::Directive(dir) => {
                    items.push(AssemblyItem::Directive(dir, stmt.span));
                }
                StatementKind::Instruction { mnemonic, operands } => {
                    match expand_instruction(&mnemonic, &operands, stmt.span) {
                        Ok(insts) => {
                            for inst in insts {
                                items.push(AssemblyItem::Instruction(inst));
                            }
                        }
                        Err(err) => {
                            self.diagnostics.push(AsmDiagnostic::error(err, stmt.span));
                        }
                    }
                }
            }
        }

        if self.has_errors() {
            let reporter = DiagnosticReporter::new(file_name, source);
            return Err(reporter.render(&self.diagnostics));
        }

        let mut symbols = SymbolTable::new();
        let mut current_section = SectionKind::Text;
        let mut text_offset = 0u32;
        let mut data_offset = 0u32;
        let mut bss_offset = 0u32;

        let get_current_addr = |sec: SectionKind,
                                text_off: u32,
                                data_off: u32,
                                bss_off: u32,
                                cfg: &AssemblerConfig|
         -> u32 {
            match sec {
                SectionKind::Text => cfg.text_base + text_off,
                SectionKind::Data | SectionKind::RoData => cfg.data_base + data_off,
                SectionKind::Bss => cfg.bss_base + bss_off,
            }
        };

        for item in &items {
            match item {
                AssemblyItem::Label(name, span) => {
                    let addr = get_current_addr(
                        current_section,
                        text_offset,
                        data_offset,
                        bss_offset,
                        &self.config,
                    );
                    let sym = Symbol {
                        name: name.clone(),
                        section: current_section,
                        address: addr,
                        is_global: false,
                    };
                    if let Err(e) = symbols.insert_symbol(sym) {
                        self.diagnostics.push(AsmDiagnostic::error(e, *span));
                    }
                }
                AssemblyItem::Directive(dir, span) => match dir {
                    DirectiveKind::Text => current_section = SectionKind::Text,
                    DirectiveKind::Data => current_section = SectionKind::Data,
                    DirectiveKind::Bss => current_section = SectionKind::Bss,
                    DirectiveKind::Globl(name) => symbols.mark_global(name),
                    DirectiveKind::Equ { name, expr } => {
                        if let Some(val) = expr.eval_constant() {
                            if let Err(e) = symbols.insert_constant(name.clone(), val) {
                                self.diagnostics.push(AsmDiagnostic::error(e, *span));
                            }
                        } else {
                            self.diagnostics.push(AsmDiagnostic::error(
                                format!("expression for constant '{}' is not evaluatable", name),
                                *span,
                            ));
                        }
                    }
                    DirectiveKind::Align(pow2_or_bytes) => {
                        let align = if *pow2_or_bytes <= 16 {
                            1 << pow2_or_bytes
                        } else {
                            *pow2_or_bytes
                        };
                        let pad = |off: &mut u32, align: u32| {
                            let rem = *off % align;
                            if rem != 0 {
                                *off += align - rem;
                            }
                        };
                        match current_section {
                            SectionKind::Text => pad(&mut text_offset, align),
                            SectionKind::Data | SectionKind::RoData => pad(&mut data_offset, align),
                            SectionKind::Bss => pad(&mut bss_offset, align),
                        }
                    }
                    DirectiveKind::Word(exprs) => {
                        let bytes = (exprs.len() * 4) as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                    DirectiveKind::Byte(exprs) => {
                        let bytes = exprs.len() as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                    DirectiveKind::Half(exprs) => {
                        let bytes = (exprs.len() * 2) as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                    DirectiveKind::Asciz(s) => {
                        let bytes = (s.len() + 1) as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                    DirectiveKind::Ascii(s) => {
                        let bytes = s.len() as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                    DirectiveKind::Zero(size) => {
                        let bytes = *size as u32;
                        match current_section {
                            SectionKind::Text => text_offset += bytes,
                            SectionKind::Data | SectionKind::RoData => data_offset += bytes,
                            SectionKind::Bss => bss_offset += bytes,
                        }
                    }
                },
                AssemblyItem::Instruction(_) => match current_section {
                    SectionKind::Text => text_offset += 4,
                    SectionKind::Data | SectionKind::RoData => data_offset += 4,
                    SectionKind::Bss => bss_offset += 4,
                },
            }
        }

        if self.has_errors() {
            let reporter = DiagnosticReporter::new(file_name, source);
            return Err(reporter.render(&self.diagnostics));
        }

        current_section = SectionKind::Text;
        let mut current_pc = self.config.text_base;
        let mut text_data = Vec::new();
        let mut data_data = Vec::new();
        let mut bss_size = 0usize;

        for item in &items {
            match item {
                AssemblyItem::Label(_, _) => {}
                AssemblyItem::Directive(dir, span) => match dir {
                    DirectiveKind::Text => {
                        current_section = SectionKind::Text;
                        current_pc = self.config.text_base + text_data.len() as u32;
                    }
                    DirectiveKind::Data => {
                        current_section = SectionKind::Data;
                        current_pc = self.config.data_base + data_data.len() as u32;
                    }
                    DirectiveKind::Bss => {
                        current_section = SectionKind::Bss;
                        current_pc = self.config.bss_base + bss_size as u32;
                    }
                    DirectiveKind::Globl(_) | DirectiveKind::Equ { .. } => {}
                    DirectiveKind::Align(pow2_or_bytes) => {
                        let align = if *pow2_or_bytes <= 16 {
                            1 << pow2_or_bytes
                        } else {
                            *pow2_or_bytes
                        };
                        let pad_vec = |vec: &mut Vec<u8>, align: usize| {
                            let rem = vec.len() % align;
                            if rem != 0 {
                                vec.resize(vec.len() + (align - rem), 0);
                            }
                        };
                        match current_section {
                            SectionKind::Text => {
                                pad_vec(&mut text_data, align as usize);
                                current_pc = self.config.text_base + text_data.len() as u32;
                            }
                            SectionKind::Data | SectionKind::RoData => {
                                pad_vec(&mut data_data, align as usize);
                                current_pc = self.config.data_base + data_data.len() as u32;
                            }
                            SectionKind::Bss => {
                                let rem = bss_size % (align as usize);
                                if rem != 0 {
                                    bss_size += (align as usize) - rem;
                                }
                                current_pc = self.config.bss_base + bss_size as u32;
                            }
                        }
                    }
                    DirectiveKind::Word(exprs) => {
                        for expr in exprs {
                            match self.resolve_expr(expr, current_pc, &symbols, *span) {
                                Ok(val) => {
                                    let bytes = (val as u32).to_le_bytes();
                                    match current_section {
                                        SectionKind::Text => text_data.extend_from_slice(&bytes),
                                        SectionKind::Data | SectionKind::RoData => {
                                            data_data.extend_from_slice(&bytes)
                                        }
                                        SectionKind::Bss => bss_size += 4,
                                    }
                                }
                                Err(e) => self.diagnostics.push(e),
                            }
                        }
                    }
                    DirectiveKind::Byte(exprs) => {
                        for expr in exprs {
                            match self.resolve_expr(expr, current_pc, &symbols, *span) {
                                Ok(val) => {
                                    let byte = val as u8;
                                    match current_section {
                                        SectionKind::Text => text_data.push(byte),
                                        SectionKind::Data | SectionKind::RoData => {
                                            data_data.push(byte)
                                        }
                                        SectionKind::Bss => bss_size += 1,
                                    }
                                }
                                Err(e) => self.diagnostics.push(e),
                            }
                        }
                    }
                    DirectiveKind::Half(exprs) => {
                        for expr in exprs {
                            match self.resolve_expr(expr, current_pc, &symbols, *span) {
                                Ok(val) => {
                                    let bytes = (val as u16).to_le_bytes();
                                    match current_section {
                                        SectionKind::Text => text_data.extend_from_slice(&bytes),
                                        SectionKind::Data | SectionKind::RoData => {
                                            data_data.extend_from_slice(&bytes)
                                        }
                                        SectionKind::Bss => bss_size += 2,
                                    }
                                }
                                Err(e) => self.diagnostics.push(e),
                            }
                        }
                    }
                    DirectiveKind::Asciz(s) => match current_section {
                        SectionKind::Text => {
                            text_data.extend_from_slice(s.as_bytes());
                            text_data.push(0);
                        }
                        SectionKind::Data | SectionKind::RoData => {
                            data_data.extend_from_slice(s.as_bytes());
                            data_data.push(0);
                        }
                        SectionKind::Bss => bss_size += s.len() + 1,
                    },
                    DirectiveKind::Ascii(s) => match current_section {
                        SectionKind::Text => text_data.extend_from_slice(s.as_bytes()),
                        SectionKind::Data | SectionKind::RoData => {
                            data_data.extend_from_slice(s.as_bytes())
                        }
                        SectionKind::Bss => bss_size += s.len(),
                    },
                    DirectiveKind::Zero(size) => match current_section {
                        SectionKind::Text => text_data.resize(text_data.len() + *size, 0),
                        SectionKind::Data | SectionKind::RoData => {
                            data_data.resize(data_data.len() + *size, 0)
                        }
                        SectionKind::Bss => bss_size += *size,
                    },
                },
                AssemblyItem::Instruction(inst) => {
                    match self.encode_concrete_inst(inst, current_pc, &symbols) {
                        Ok(word) => {
                            let bytes = word.to_le_bytes();
                            match current_section {
                                SectionKind::Text => text_data.extend_from_slice(&bytes),
                                SectionKind::Data | SectionKind::RoData => {
                                    data_data.extend_from_slice(&bytes)
                                }
                                SectionKind::Bss => bss_size += 4,
                            }
                            current_pc += 4;
                        }
                        Err(e) => {
                            self.diagnostics.push(e);
                            current_pc += 4;
                        }
                    }
                }
            }
        }

        if self.has_errors() {
            let reporter = DiagnosticReporter::new(file_name, source);
            return Err(reporter.render(&self.diagnostics));
        }

        let entry_point = if let Some(sym) = symbols.get_symbol("_start") {
            sym.address
        } else if let Some(sym) = symbols.get_symbol("main") {
            sym.address
        } else {
            self.config.text_base
        };

        let mut elf = ElfBuilder::new(entry_point);

        elf.add_section(ElfSection {
            name: ".text".to_string(),
            kind: SectionKind::Text,
            address: self.config.text_base,
            data: text_data,
            is_nobits: false,
            is_exec: true,
            is_write: false,
        });

        if !data_data.is_empty() {
            elf.add_section(ElfSection {
                name: ".data".to_string(),
                kind: SectionKind::Data,
                address: self.config.data_base,
                data: data_data,
                is_nobits: false,
                is_exec: false,
                is_write: true,
            });
        }

        if bss_size > 0 {
            elf.add_section(ElfSection {
                name: ".bss".to_string(),
                kind: SectionKind::Bss,
                address: self.config.bss_base,
                data: vec![0u8; bss_size],
                is_nobits: true,
                is_exec: false,
                is_write: true,
            });
        }

        for sym in symbols.symbols() {
            elf.add_symbol(sym.clone());
        }

        Ok(elf.build())
    }

    fn resolve_expr(
        &self,
        expr: &Expr,
        current_pc: u32,
        symbols: &SymbolTable,
        span: Span,
    ) -> Result<i64, AsmDiagnostic> {
        match expr {
            Expr::Number(n) => Ok(*n),
            Expr::Symbol(name) => {
                if let Some(val) = symbols.get_constant(name) {
                    Ok(val)
                } else if let Some(sym) = symbols.get_symbol(name) {
                    Ok(sym.address as i64)
                } else {
                    Err(AsmDiagnostic::error(
                        format!("undefined symbol '{}'", name),
                        span,
                    ))
                }
            }
            Expr::Hi(e) => {
                let val = self.resolve_expr(e, current_pc, symbols, span)?;
                let upper = ((val as u32).wrapping_add(0x800)) >> 12;
                Ok(((upper & 0xf_ffff) << 12) as i64)
            }
            Expr::Lo(e) => {
                let val = self.resolve_expr(e, current_pc, symbols, span)?;
                let lower = ((val as u32) & 0xfff) as i32;
                Ok(((lower << 20) >> 20) as i64)
            }
            Expr::PcrelHi(e) => {
                let target = self.resolve_expr(e, current_pc, symbols, span)?;
                let offset = (target as i32).wrapping_sub(current_pc as i32);
                let upper = ((offset as u32).wrapping_add(0x800)) >> 12;
                Ok(((upper & 0xf_ffff) << 12) as i64)
            }
            Expr::PcrelLo(e) => {
                let target = self.resolve_expr(e, current_pc, symbols, span)?;
                let offset = (target as i32).wrapping_sub(current_pc as i32);
                let lower = ((offset as u32) & 0xfff) as i32;
                Ok(((lower << 20) >> 20) as i64)
            }
            Expr::Binary { op, left, right } => {
                let l = self.resolve_expr(left, current_pc, symbols, span)?;
                let r = self.resolve_expr(right, current_pc, symbols, span)?;
                match op {
                    BinOp::Add => Ok(l + r),
                    BinOp::Sub => Ok(l - r),
                }
            }
        }
    }

    fn encode_concrete_inst(
        &mut self,
        inst: &ConcreteInst,
        current_pc: u32,
        symbols: &SymbolTable,
    ) -> Result<u32, AsmDiagnostic> {
        let name = inst.mnemonic.as_str();
        let ops = &inst.operands;
        let span = inst.span;

        if let Some(Operand::Reg(Register::ZERO)) = ops.first() {
            if name != "nop"
                && name != "j"
                && name != "jr"
                && name != "ret"
                && name != "sb"
                && name != "sh"
                && name != "sw"
                && !name.starts_with('b')
                && !name.starts_with('j')
            {
                self.diagnostics.push(
                    AsmDiagnostic::warning(
                        format!("instruction '{}' uses 'zero' (x0) as destination; result will be discarded", name),
                        span,
                    )
                    .with_note("writes to x0 are hardwired to zero in RISC-V"),
                );
            }
        }

        let get_reg = |idx: usize| -> Result<Register, AsmDiagnostic> {
            match ops.get(idx) {
                Some(Operand::Reg(r)) => Ok(*r),
                _ => Err(AsmDiagnostic::error(
                    format!(
                        "instruction '{}' expects register at operand {}",
                        name,
                        idx + 1
                    ),
                    span,
                )),
            }
        };

        let get_imm = |idx: usize| -> Result<i32, AsmDiagnostic> {
            match ops.get(idx) {
                Some(Operand::Imm(e)) => {
                    let val = self.resolve_expr(e, current_pc, symbols, span)?;
                    Ok(val as i32)
                }
                _ => Err(AsmDiagnostic::error(
                    format!(
                        "instruction '{}' expects immediate expression at operand {}",
                        name,
                        idx + 1
                    ),
                    span,
                )),
            }
        };

        let get_branch_offset = |idx: usize| -> Result<i32, AsmDiagnostic> {
            match ops.get(idx) {
                Some(Operand::Imm(e)) => {
                    let target = self.resolve_expr(e, current_pc, symbols, span)?;
                    let offset = (target as i32).wrapping_sub(current_pc as i32);
                    if offset % 2 != 0 {
                        return Err(AsmDiagnostic::error(
                            format!("branch target address 0x{:x} is not 2-byte aligned", target),
                            span,
                        ));
                    }
                    if !(-4096..=4094).contains(&offset) {
                        return Err(AsmDiagnostic::error(
                            format!("branch offset {} out of range (-4096..=4094)", offset),
                            span,
                        ));
                    }
                    Ok(offset)
                }
                _ => Err(AsmDiagnostic::error(
                    format!(
                        "branch instruction '{}' expects target label/offset at operand {}",
                        name,
                        idx + 1
                    ),
                    span,
                )),
            }
        };

        let get_jump_offset = |idx: usize| -> Result<i32, AsmDiagnostic> {
            match ops.get(idx) {
                Some(Operand::Imm(e)) => {
                    let target = self.resolve_expr(e, current_pc, symbols, span)?;
                    let offset = (target as i32).wrapping_sub(current_pc as i32);
                    if offset % 2 != 0 {
                        return Err(AsmDiagnostic::error(
                            format!("jump target address 0x{:x} is not 2-byte aligned", target),
                            span,
                        ));
                    }
                    if !(-1048576..=1048574).contains(&offset) {
                        return Err(AsmDiagnostic::error(
                            format!("jump offset {} out of range (-1048576..=1048574)", offset),
                            span,
                        ));
                    }
                    Ok(offset)
                }
                _ => Err(AsmDiagnostic::error(
                    format!(
                        "jump instruction '{}' expects target label/offset at operand {}",
                        name,
                        idx + 1
                    ),
                    span,
                )),
            }
        };

        let get_mem = |idx: usize| -> Result<(Register, i32), AsmDiagnostic> {
            match ops.get(idx) {
                Some(Operand::Mem { offset, base }) => {
                    let off_val = self.resolve_expr(offset, current_pc, symbols, span)?;
                    Ok((*base, off_val as i32))
                }
                _ => Err(AsmDiagnostic::error(
                    format!(
                        "instruction '{}' expects memory operand 'offset(base)' at operand {}",
                        name,
                        idx + 1
                    ),
                    span,
                )),
            }
        };

        let inst_enum = match name {
            "add" => Instruction::Add {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "sub" => Instruction::Sub {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "sll" => Instruction::Sll {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "slt" => Instruction::Slt {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "sltu" => Instruction::Sltu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "xor" => Instruction::Xor {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "srl" => Instruction::Srl {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "sra" => Instruction::Sra {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "or" => Instruction::Or {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "and" => Instruction::And {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },

            "addi" => Instruction::Addi {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "slti" => Instruction::Slti {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "sltiu" => Instruction::Sltiu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "xori" => Instruction::Xori {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "ori" => Instruction::Ori {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "andi" => Instruction::Andi {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                imm: get_imm(2)?,
            },
            "slli" => Instruction::Slli {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                shamt: (get_imm(2)? as u32) & 0x1f,
            },
            "srli" => Instruction::Srli {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                shamt: (get_imm(2)? as u32) & 0x1f,
            },
            "srai" => Instruction::Srai {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                shamt: (get_imm(2)? as u32) & 0x1f,
            },

            "lui" => {
                let imm = get_imm(1)?;
                let imm20 = if (imm & 0xfff) == 0 && !(0..=0xf_ffff).contains(&imm) {
                    imm
                } else {
                    imm << 12
                };
                Instruction::Lui {
                    rd: get_reg(0)?,
                    imm: imm20,
                }
            }
            "auipc" => {
                let imm = get_imm(1)?;
                let imm20 = if (imm & 0xfff) == 0 && !(0..=0xf_ffff).contains(&imm) {
                    imm
                } else {
                    imm << 12
                };
                Instruction::Auipc {
                    rd: get_reg(0)?,
                    imm: imm20,
                }
            }

            "jal" => {
                if ops.len() == 1 {
                    Instruction::Jal {
                        rd: Register::RA,
                        offset: get_jump_offset(0)?,
                    }
                } else {
                    Instruction::Jal {
                        rd: get_reg(0)?,
                        offset: get_jump_offset(1)?,
                    }
                }
            }
            "jalr" => {
                if ops.len() == 1 {
                    Instruction::Jalr {
                        rd: Register::RA,
                        rs1: get_reg(0)?,
                        offset: 0,
                    }
                } else if ops.len() == 2 {
                    if let Ok((base, off)) = get_mem(1) {
                        Instruction::Jalr {
                            rd: get_reg(0)?,
                            rs1: base,
                            offset: off,
                        }
                    } else {
                        Instruction::Jalr {
                            rd: get_reg(0)?,
                            rs1: get_reg(1)?,
                            offset: 0,
                        }
                    }
                } else {
                    Instruction::Jalr {
                        rd: get_reg(0)?,
                        rs1: get_reg(1)?,
                        offset: get_imm(2)?,
                    }
                }
            }

            "beq" => Instruction::Beq {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },
            "bne" => Instruction::Bne {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },
            "blt" => Instruction::Blt {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },
            "bge" => Instruction::Bge {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },
            "bltu" => Instruction::Bltu {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },
            "bgeu" => Instruction::Bgeu {
                rs1: get_reg(0)?,
                rs2: get_reg(1)?,
                offset: get_branch_offset(2)?,
            },

            "lb" => {
                let (base, off) = get_mem(1)?;
                Instruction::Lb {
                    rd: get_reg(0)?,
                    rs1: base,
                    offset: off,
                }
            }
            "lh" => {
                let (base, off) = get_mem(1)?;
                Instruction::Lh {
                    rd: get_reg(0)?,
                    rs1: base,
                    offset: off,
                }
            }
            "lw" => {
                let (base, off) = get_mem(1)?;
                Instruction::Lw {
                    rd: get_reg(0)?,
                    rs1: base,
                    offset: off,
                }
            }
            "lbu" => {
                let (base, off) = get_mem(1)?;
                Instruction::Lbu {
                    rd: get_reg(0)?,
                    rs1: base,
                    offset: off,
                }
            }
            "lhu" => {
                let (base, off) = get_mem(1)?;
                Instruction::Lhu {
                    rd: get_reg(0)?,
                    rs1: base,
                    offset: off,
                }
            }

            "sb" => {
                let (base, off) = get_mem(1)?;
                Instruction::Sb {
                    rs1: base,
                    rs2: get_reg(0)?,
                    offset: off,
                }
            }
            "sh" => {
                let (base, off) = get_mem(1)?;
                Instruction::Sh {
                    rs1: base,
                    rs2: get_reg(0)?,
                    offset: off,
                }
            }
            "sw" => {
                let (base, off) = get_mem(1)?;
                Instruction::Sw {
                    rs1: base,
                    rs2: get_reg(0)?,
                    offset: off,
                }
            }

            "ecall" => Instruction::Ecall,
            "ebreak" => Instruction::Ebreak,
            "fence" => Instruction::Fence {
                pred: 0xf,
                succ: 0xf,
            },
            "fence.i" => Instruction::FenceI,

            "mul" => Instruction::Mul {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "mulh" => Instruction::Mulh {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "mulhsu" => Instruction::Mulhsu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "mulhu" => Instruction::Mulhu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "div" => Instruction::Div {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "divu" => Instruction::Divu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "rem" => Instruction::Rem {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },
            "remu" => Instruction::Remu {
                rd: get_reg(0)?,
                rs1: get_reg(1)?,
                rs2: get_reg(2)?,
            },

            _ => {
                return Err(AsmDiagnostic::error(
                    format!("unknown instruction mnemonic '{}'", name),
                    span,
                ))
            }
        };

        Ok(encode(&inst_enum))
    }
}
