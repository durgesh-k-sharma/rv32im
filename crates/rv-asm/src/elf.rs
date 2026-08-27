//! Pure Rust ELF32 Executable (ET_EXEC, EM_RISCV) generator.

use crate::symbol::{SectionKind, Symbol};

pub struct ElfSection {
    pub name: String,
    pub kind: SectionKind,
    pub address: u32,
    pub data: Vec<u8>,
    pub is_nobits: bool,
    pub is_exec: bool,
    pub is_write: bool,
}

pub struct ElfBuilder {
    entry_point: u32,
    sections: Vec<ElfSection>,
    symbols: Vec<Symbol>,
}

impl ElfBuilder {
    pub fn new(entry_point: u32) -> Self {
        Self {
            entry_point,
            sections: Vec::new(),
            symbols: Vec::new(),
        }
    }

    pub fn add_section(&mut self, section: ElfSection) {
        self.sections.push(section);
    }

    pub fn add_symbol(&mut self, symbol: Symbol) {
        self.symbols.push(symbol);
    }

    pub fn build(self) -> Vec<u8> {
        let mut buffer = Vec::new();

        // 1. Prepare String Tables (.shstrtab and .strtab)
        let mut shstrtab = vec![0u8];
        let mut strtab = vec![0u8];

        let mut get_shstr_offset = |name: &str| -> u32 {
            let offset = shstrtab.len() as u32;
            shstrtab.extend_from_slice(name.as_bytes());
            shstrtab.push(0);
            offset
        };

        let mut get_str_offset = |name: &str| -> u32 {
            let offset = strtab.len() as u32;
            strtab.extend_from_slice(name.as_bytes());
            strtab.push(0);
            offset
        };

        let mut sec_name_offsets = Vec::new();
        for sec in &self.sections {
            sec_name_offsets.push(get_shstr_offset(&sec.name));
        }
        let shstr_symtab = get_shstr_offset(".symtab");
        let shstr_strtab = get_shstr_offset(".strtab");
        let shstr_shstrtab = get_shstr_offset(".shstrtab");

        // 2. Prepare Symbol Table
        let mut symtab_entries = Vec::new();
        symtab_entries.push((0u32, 0u32, 0u32, 0u8, 0u16));

        let mut local_symbols = Vec::new();
        let mut global_symbols = Vec::new();
        for sym in &self.symbols {
            if sym.is_global {
                global_symbols.push(sym);
            } else {
                local_symbols.push(sym);
            }
        }

        let first_global_index = 1 + local_symbols.len() as u32;

        let find_sec_index = |kind: SectionKind| -> u16 {
            for (idx, sec) in self.sections.iter().enumerate() {
                if sec.kind == kind {
                    return (idx + 1) as u16;
                }
            }
            1
        };

        for sym in local_symbols {
            let st_name = get_str_offset(&sym.name);
            let st_shndx = find_sec_index(sym.section);
            let st_info = 0u8;
            symtab_entries.push((st_name, sym.address, 0u32, st_info, st_shndx));
        }

        for sym in global_symbols {
            let st_name = get_str_offset(&sym.name);
            let st_shndx = find_sec_index(sym.section);
            let st_info = 1u8 << 4;
            symtab_entries.push((st_name, sym.address, 0u32, st_info, st_shndx));
        }

        let mut symtab_bytes = Vec::with_capacity(symtab_entries.len() * 16);
        for (st_name, st_value, st_size, st_info, st_shndx) in symtab_entries {
            symtab_bytes.extend_from_slice(&st_name.to_le_bytes());
            symtab_bytes.extend_from_slice(&st_value.to_le_bytes());
            symtab_bytes.extend_from_slice(&st_size.to_le_bytes());
            symtab_bytes.push(st_info);
            symtab_bytes.push(0);
            symtab_bytes.extend_from_slice(&st_shndx.to_le_bytes());
        }

        // 3. Layout File Offsets
        let ehdr_size = 52usize;
        let phdr_size = 32usize;
        let shdr_size = 40usize;

        let mut phdr_list: Vec<(u32, u32, u32, u32)> = Vec::new();
        for sec in &self.sections {
            if !sec.is_nobits {
                let flags: u32 = if sec.is_exec {
                    4 | 1
                } else if sec.is_write {
                    4 | 2
                } else {
                    4
                };
                phdr_list.push((
                    sec.address,
                    sec.data.len() as u32,
                    sec.data.len() as u32,
                    flags,
                ));
            } else {
                phdr_list.push((sec.address, 0u32, sec.data.len() as u32, 4 | 2));
            }
        }

        let phnum = phdr_list.len() as u16;
        let phoff = ehdr_size as u32;

        let align_to = |off: usize, align: usize| -> usize { (off + align - 1) & !(align - 1) };

        let mut current_file_offset = ehdr_size + (phnum as usize * phdr_size);
        current_file_offset = align_to(current_file_offset, 16);

        let mut sec_offsets = Vec::new();
        for sec in &self.sections {
            if !sec.is_nobits {
                current_file_offset = align_to(current_file_offset, 16);
                sec_offsets.push((current_file_offset as u32, sec.data.len() as u32));
                current_file_offset += sec.data.len();
            } else {
                sec_offsets.push((0u32, sec.data.len() as u32));
            }
        }

        current_file_offset = align_to(current_file_offset, 4);
        let symtab_offset = current_file_offset as u32;
        let symtab_size = symtab_bytes.len() as u32;
        current_file_offset += symtab_bytes.len();

        current_file_offset = align_to(current_file_offset, 1);
        let strtab_offset = current_file_offset as u32;
        let strtab_size = strtab.len() as u32;
        current_file_offset += strtab.len();

        current_file_offset = align_to(current_file_offset, 1);
        let shstrtab_offset = current_file_offset as u32;
        let shstrtab_size = shstrtab.len() as u32;
        current_file_offset += shstrtab.len();

        current_file_offset = align_to(current_file_offset, 4);
        let shoff = current_file_offset as u32;
        let shnum = (1 + self.sections.len() + 3) as u16;
        let shstrndx = shnum - 1;

        // 4. ELF Header (52 bytes)
        buffer.extend_from_slice(&[0x7f, b'E', b'L', b'F', 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        buffer.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
        buffer.extend_from_slice(&243u16.to_le_bytes()); // EM_RISCV
        buffer.extend_from_slice(&1u32.to_le_bytes());
        buffer.extend_from_slice(&self.entry_point.to_le_bytes());
        buffer.extend_from_slice(&phoff.to_le_bytes());
        buffer.extend_from_slice(&shoff.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&(ehdr_size as u16).to_le_bytes());
        buffer.extend_from_slice(&(phdr_size as u16).to_le_bytes());
        buffer.extend_from_slice(&phnum.to_le_bytes());
        buffer.extend_from_slice(&(shdr_size as u16).to_le_bytes());
        buffer.extend_from_slice(&shnum.to_le_bytes());
        buffer.extend_from_slice(&shstrndx.to_le_bytes());

        // 5. Program Headers
        for (i, (vaddr, filesz, memsz, flags)) in phdr_list.iter().enumerate() {
            let offset = sec_offsets[i].0;
            buffer.extend_from_slice(&1u32.to_le_bytes()); // PT_LOAD
            buffer.extend_from_slice(&offset.to_le_bytes());
            buffer.extend_from_slice(&vaddr.to_le_bytes());
            buffer.extend_from_slice(&vaddr.to_le_bytes());
            buffer.extend_from_slice(&filesz.to_le_bytes());
            buffer.extend_from_slice(&memsz.to_le_bytes());
            buffer.extend_from_slice(&flags.to_le_bytes());
            buffer.extend_from_slice(&0x1000u32.to_le_bytes());
        }

        // 6. Section Data
        for (i, sec) in self.sections.iter().enumerate() {
            if !sec.is_nobits {
                let target_offset = sec_offsets[i].0 as usize;
                while buffer.len() < target_offset {
                    buffer.push(0);
                }
                buffer.extend_from_slice(&sec.data);
            }
        }

        while buffer.len() < symtab_offset as usize {
            buffer.push(0);
        }
        buffer.extend_from_slice(&symtab_bytes);

        while buffer.len() < strtab_offset as usize {
            buffer.push(0);
        }
        buffer.extend_from_slice(&strtab);

        while buffer.len() < shstrtab_offset as usize {
            buffer.push(0);
        }
        buffer.extend_from_slice(&shstrtab);

        // 7. Section Headers
        while buffer.len() < shoff as usize {
            buffer.push(0);
        }

        // Null section header
        buffer.extend_from_slice(&[0u8; 40]);

        // Program section headers
        for (i, sec) in self.sections.iter().enumerate() {
            let sh_name = sec_name_offsets[i];
            let sh_type = if sec.is_nobits { 8u32 } else { 1u32 };
            let mut sh_flags = 0x2u32; // SHF_ALLOC
            if sec.is_exec {
                sh_flags |= 0x4;
            }
            if sec.is_write {
                sh_flags |= 0x1;
            }
            let (sh_offset, sh_size) = sec_offsets[i];
            let sh_addr = sec.address;
            let sh_link = 0u32;
            let sh_info = 0u32;
            let sh_addralign = 4u32;
            let sh_entsize = 0u32;

            buffer.extend_from_slice(&sh_name.to_le_bytes());
            buffer.extend_from_slice(&sh_type.to_le_bytes());
            buffer.extend_from_slice(&sh_flags.to_le_bytes());
            buffer.extend_from_slice(&sh_addr.to_le_bytes());
            buffer.extend_from_slice(&sh_offset.to_le_bytes());
            buffer.extend_from_slice(&sh_size.to_le_bytes());
            buffer.extend_from_slice(&sh_link.to_le_bytes());
            buffer.extend_from_slice(&sh_info.to_le_bytes());
            buffer.extend_from_slice(&sh_addralign.to_le_bytes());
            buffer.extend_from_slice(&sh_entsize.to_le_bytes());
        }

        // .symtab header
        let symtab_strtab_idx = (1 + self.sections.len() + 1) as u32;
        buffer.extend_from_slice(&shstr_symtab.to_le_bytes());
        buffer.extend_from_slice(&2u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&symtab_offset.to_le_bytes());
        buffer.extend_from_slice(&symtab_size.to_le_bytes());
        buffer.extend_from_slice(&symtab_strtab_idx.to_le_bytes());
        buffer.extend_from_slice(&first_global_index.to_le_bytes());
        buffer.extend_from_slice(&4u32.to_le_bytes());
        buffer.extend_from_slice(&16u32.to_le_bytes());

        // .strtab header
        buffer.extend_from_slice(&shstr_strtab.to_le_bytes());
        buffer.extend_from_slice(&3u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&strtab_offset.to_le_bytes());
        buffer.extend_from_slice(&strtab_size.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&1u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());

        // .shstrtab header
        buffer.extend_from_slice(&shstr_shstrtab.to_le_bytes());
        buffer.extend_from_slice(&3u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&shstrtab_offset.to_le_bytes());
        buffer.extend_from_slice(&shstrtab_size.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&1u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());

        buffer
    }
}
