//! Symbol table and section representation for RISC-V assembler.

use std::collections::{HashMap, HashSet};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SectionKind {
    Text,
    Data,
    Bss,
    RoData,
}

impl SectionKind {
    pub fn name(&self) -> &'static str {
        match self {
            SectionKind::Text => ".text",
            SectionKind::Data => ".data",
            SectionKind::Bss => ".bss",
            SectionKind::RoData => ".rodata",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub section: SectionKind,
    pub address: u32,
    pub is_global: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SymbolTable {
    symbols: HashMap<String, Symbol>,
    constants: HashMap<String, i64>,
    globals: HashSet<String>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_symbol(&mut self, mut symbol: Symbol) -> Result<(), String> {
        if self.symbols.contains_key(&symbol.name) {
            return Err(format!("duplicate symbol definition '{}'", symbol.name));
        }
        if self.globals.contains(&symbol.name) {
            symbol.is_global = true;
        }
        self.symbols.insert(symbol.name.clone(), symbol);
        Ok(())
    }

    pub fn insert_constant(&mut self, name: String, val: i64) -> Result<(), String> {
        if self.constants.contains_key(&name) {
            return Err(format!("duplicate constant definition '{}'", name));
        }
        self.constants.insert(name, val);
        Ok(())
    }

    pub fn get_symbol(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }

    pub fn get_constant(&self, name: &str) -> Option<i64> {
        self.constants.get(name).copied()
    }

    pub fn mark_global(&mut self, name: &str) {
        self.globals.insert(name.to_string());
        if let Some(sym) = self.symbols.get_mut(name) {
            sym.is_global = true;
        }
    }

    pub fn symbols(&self) -> impl Iterator<Item = &Symbol> {
        self.symbols.values()
    }
}
