//! ELF32 binary loader for the RV32IM Simulator.

use crate::error::SimError;
use crate::memory::Memory;
use object::{Object, ObjectSegment, ObjectSymbol};
use std::collections::HashMap;

pub struct LoadedElf {
    pub entry_point: u32,
    pub symbols: HashMap<String, u32>,
    pub tohost_addr: Option<u32>,
    pub fromhost_addr: Option<u32>,
}

pub struct ElfLoader;

impl ElfLoader {
    pub fn load_elf(elf_bytes: &[u8], memory: &mut Memory) -> Result<LoadedElf, SimError> {
        let obj = object::File::parse(elf_bytes)
            .map_err(|e| SimError::ElfLoadError(format!("failed to parse ELF file: {}", e)))?;

        // 1. Load PT_LOAD segments into memory
        for segment in obj.segments() {
            let vaddr = segment.address() as u32;
            let data = segment.data().map_err(|e| {
                SimError::ElfLoadError(format!("failed to read segment data: {}", e))
            })?;
            memory.load_bytes(vaddr, data)?;

            // If mem_size > file_size (BSS in segment)
            let mem_size = segment.size() as u32;
            let file_size = data.len() as u32;
            if mem_size > file_size {
                let bss_start = vaddr + file_size;
                let bss_len = (mem_size - file_size) as usize;
                let zeros = vec![0u8; bss_len];
                memory.load_bytes(bss_start, &zeros)?;
            }
        }

        // 2. Extract symbol table
        let mut symbols = HashMap::new();
        for sym in obj.symbols() {
            if let Ok(name) = sym.name() {
                symbols.insert(name.to_string(), sym.address() as u32);
            }
        }

        let tohost_addr = symbols.get("tohost").copied();
        let fromhost_addr = symbols.get("fromhost").copied();
        let entry_point = obj.entry() as u32;

        Ok(LoadedElf {
            entry_point,
            symbols,
            tohost_addr,
            fromhost_addr,
        })
    }
}
