//! RV32IM Assembler and Simulator CLI tool.

#![deny(unsafe_code)]

use clap::{Parser, Subcommand};
use rv_asm::{Assembler, AssemblerConfig};
use rv_isa::decode;
use rv_sim::{ElfLoader, Memory, Simulator, StepOutcome};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "rv32im", author, version, about = "RV32IM Assembler & Simulator", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Assemble a RISC-V assembly file (.s) into an ELF32 executable
    Asm {
        /// Input assembly file path
        input: PathBuf,

        /// Output ELF file path (default: <input>.elf)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Virtual address base for .text segment (e.g. 0x00400000)
        #[arg(long, default_value = "0x00400000")]
        text_base: String,
    },

    /// Run an ELF32 executable in the RV32IM simulator
    Run {
        /// Path to ELF32 binary
        program: PathBuf,

        /// Enable riscv-tests conformance mode (tohost watcher)
        #[arg(long)]
        conformance: bool,

        /// Maximum memory size in bytes (default: 16 MiB)
        #[arg(long, default_value = "16777216")]
        mem_size: usize,

        /// Maximum instructions to execute before aborting
        #[arg(long)]
        max_inst: Option<u64>,
    },

    /// Interactive debugger for an ELF32 executable
    Debug {
        /// Path to ELF32 binary
        program: PathBuf,

        /// Maximum memory size in bytes (default: 16 MiB)
        #[arg(long, default_value = "16777216")]
        mem_size: usize,
    },

    /// Inspect headers and symbol table of an ELF32 executable
    Info {
        /// Path to ELF32 binary
        program: PathBuf,
    },
}

fn parse_hex_or_dec(s: &str) -> Result<u32, String> {
    let s = s.trim();
    if let Some(stripped) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(stripped, 16).map_err(|e| format!("invalid hex: {}", e))
    } else {
        s.parse::<u32>().map_err(|e| format!("invalid int: {}", e))
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Asm {
            input,
            output,
            text_base,
        } => {
            let src = match fs::read_to_string(&input) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error reading file '{:?}': {}", input, e);
                    return ExitCode::FAILURE;
                }
            };

            let text_base_val = match parse_hex_or_dec(&text_base) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Invalid text base '{}': {}", text_base, e);
                    return ExitCode::FAILURE;
                }
            };

            let config = AssemblerConfig {
                text_base: text_base_val,
                data_base: text_base_val + 0x0040_0000,
                bss_base: text_base_val + 0x0044_0000,
            };

            let mut asm = Assembler::new(config);
            let filename = input.to_string_lossy();
            let elf_bytes = match asm.assemble(&filename, &src) {
                Ok(bytes) => bytes,
                Err(diag_output) => {
                    eprint!("{}", diag_output);
                    return ExitCode::FAILURE;
                }
            };

            let out_path = output.unwrap_or_else(|| input.with_extension("elf"));
            if let Err(e) = fs::write(&out_path, &elf_bytes) {
                eprintln!("Error writing output ELF '{:?}': {}", out_path, e);
                return ExitCode::FAILURE;
            }

            println!(
                "Assembled '{:?}' -> '{:?}' ({} bytes)",
                input,
                out_path,
                elf_bytes.len()
            );
            ExitCode::SUCCESS
        }

        Commands::Run {
            program,
            conformance,
            mem_size,
            max_inst,
        } => {
            let elf_bytes = match fs::read(&program) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("Error reading ELF file '{:?}': {}", program, e);
                    return ExitCode::FAILURE;
                }
            };

            let mut memory = Memory::new(mem_size);
            let loaded = match ElfLoader::load_elf(&elf_bytes, &mut memory) {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("Error loading ELF: {}", e);
                    return ExitCode::FAILURE;
                }
            };

            let mut sim = Simulator::new(memory);
            sim.set_entry_point(loaded.entry_point);
            sim.symbols = loaded.symbols;
            sim.tohost_addr = loaded.tohost_addr;
            sim.conformance_mode = conformance;

            // Initialize stack pointer (SP) to top of memory region aligned to 16 bytes
            let sp_init = 0x7fff_0000u32;
            sim.cpu.write_reg(rv_isa::Register::SP, sp_init);

            match sim.run(max_inst) {
                Ok(StepOutcome::Halted { exit_code }) => {
                    if conformance {
                        println!("Conformance test PASSED (exit code: {})", exit_code);
                    } else if exit_code != 0 {
                        eprintln!("\nProgram exited with code: {}", exit_code);
                    }
                    if exit_code == 0 {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Ok(StepOutcome::Breakpoint(addr)) => {
                    println!("\nSimulation hit breakpoint at 0x{:08x}", addr);
                    ExitCode::SUCCESS
                }
                Ok(StepOutcome::Ebreak) => {
                    println!("\nSimulation hit ebreak at 0x{:08x}", sim.cpu.pc);
                    ExitCode::SUCCESS
                }
                Ok(StepOutcome::Continue) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("\nSimulation Error: {}", e);
                    eprintln!(
                        "State: PC=0x{:08x}, Instructions={}",
                        sim.cpu.pc, sim.instruction_count
                    );
                    ExitCode::FAILURE
                }
            }
        }

        Commands::Debug { program, mem_size } => {
            let elf_bytes = match fs::read(&program) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("Error reading ELF file '{:?}': {}", program, e);
                    return ExitCode::FAILURE;
                }
            };

            let mut memory = Memory::new(mem_size);
            let loaded = match ElfLoader::load_elf(&elf_bytes, &mut memory) {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("Error loading ELF: {}", e);
                    return ExitCode::FAILURE;
                }
            };

            let mut sim = Simulator::new(memory);
            sim.set_entry_point(loaded.entry_point);
            sim.symbols = loaded.symbols;
            sim.tohost_addr = loaded.tohost_addr;

            println!(
                "Loaded '{:?}' — Entry point: 0x{:08x}",
                program, loaded.entry_point
            );
            println!("Type 'help' for available debugger commands.\n");

            let stdin = io::stdin();
            let mut stdout = io::stdout();

            loop {
                // Disassemble current instruction
                let pc = sim.cpu.pc;
                let current_inst_str = match sim.memory.read_u32(pc) {
                    Ok(w) => match decode(w) {
                        Ok(inst) => format!("{}", inst),
                        Err(_) => format!(".word 0x{:08x}", w),
                    },
                    Err(_) => "<unmapped>".to_string(),
                };

                print!("[0x{:08x}: {}] (rv32) > ", pc, current_inst_str);
                let _ = stdout.flush();

                let mut line = String::new();
                if stdin.lock().read_line(&mut line).is_err() || line.is_empty() {
                    break;
                }

                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.is_empty() {
                    continue;
                }

                match parts[0] {
                    "s" | "step" => match sim.step() {
                        Ok(StepOutcome::Continue) => {}
                        Ok(StepOutcome::Breakpoint(b)) => println!("Hit breakpoint at 0x{:08x}", b),
                        Ok(StepOutcome::Ebreak) => println!("Hit ebreak"),
                        Ok(StepOutcome::Halted { exit_code }) => {
                            println!("Program exited with code {}", exit_code);
                            break;
                        }
                        Err(e) => eprintln!("Execution error: {}", e),
                    },
                    "c" | "continue" => match sim.run(None) {
                        Ok(StepOutcome::Breakpoint(b)) => println!("Hit breakpoint at 0x{:08x}", b),
                        Ok(StepOutcome::Ebreak) => println!("Hit ebreak"),
                        Ok(StepOutcome::Halted { exit_code }) => {
                            println!("Program exited with code {}", exit_code);
                            break;
                        }
                        Ok(StepOutcome::Continue) => {}
                        Err(e) => eprintln!("Execution error: {}", e),
                    },
                    "r" | "regs" | "info registers" => {
                        print!("{:?}", sim.cpu);
                    }
                    "b" | "break" => {
                        if parts.len() < 2 {
                            println!("Usage: break <address | symbol>");
                        } else {
                            let target = parts[1];
                            let addr = if let Some(&sym_addr) = sim.symbols.get(target) {
                                Some(sym_addr)
                            } else {
                                parse_hex_or_dec(target).ok()
                            };

                            if let Some(a) = addr {
                                sim.add_breakpoint(a);
                                println!("Breakpoint set at 0x{:08x}", a);
                            } else {
                                println!("Unknown address or symbol '{}'", target);
                            }
                        }
                    }
                    "d" | "del" | "delete" => {
                        if parts.len() < 2 {
                            sim.clear_breakpoints();
                            println!("Cleared all breakpoints");
                        } else if let Ok(addr) = parse_hex_or_dec(parts[1]) {
                            if sim.remove_breakpoint(addr) {
                                println!("Removed breakpoint at 0x{:08x}", addr);
                            } else {
                                println!("No breakpoint at 0x{:08x}", addr);
                            }
                        }
                    }
                    "x" => {
                        if parts.len() < 2 {
                            println!("Usage: x <address> [count]");
                        } else if let Ok(addr) = parse_hex_or_dec(parts[1]) {
                            let count = parts
                                .get(2)
                                .and_then(|s| s.parse::<usize>().ok())
                                .unwrap_or(4);
                            for i in 0..count {
                                let curr = addr.wrapping_add((i * 4) as u32);
                                match sim.memory.read_u32(curr) {
                                    Ok(val) => println!("0x{:08x}: 0x{:08x}", curr, val),
                                    Err(_) => println!("0x{:08x}: <unmapped>", curr),
                                }
                            }
                        }
                    }
                    "h" | "help" => {
                        println!("Available commands:");
                        println!("  step, s               Execute one instruction");
                        println!("  continue, c           Continue execution");
                        println!("  break, b <addr|sym>   Set breakpoint at address or label");
                        println!("  delete, d [addr]      Delete breakpoint (or all if omitted)");
                        println!("  regs, r               Display register file");
                        println!("  x <addr> [count]      Examine memory words");
                        println!("  help, h               Display this help message");
                        println!("  quit, q               Quit debugger");
                    }
                    "q" | "quit" => break,
                    other => println!("Unknown command '{}'. Type 'help' for commands.", other),
                }
            }

            ExitCode::SUCCESS
        }

        Commands::Info { program } => {
            let elf_bytes = match fs::read(&program) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("Error reading ELF file '{:?}': {}", program, e);
                    return ExitCode::FAILURE;
                }
            };

            let mut memory = Memory::default_16mb();
            let loaded = match ElfLoader::load_elf(&elf_bytes, &mut memory) {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("Error loading ELF: {}", e);
                    return ExitCode::FAILURE;
                }
            };

            println!("ELF32 Binary Information: {:?}", program);
            println!("  Entry Point: 0x{:08x}", loaded.entry_point);
            if let Some(th) = loaded.tohost_addr {
                println!("  tohost symbol: 0x{:08x}", th);
            }
            if let Some(fh) = loaded.fromhost_addr {
                println!("  fromhost symbol: 0x{:08x}", fh);
            }
            println!("  Symbols ({} total):", loaded.symbols.len());
            let mut sorted_syms: Vec<_> = loaded.symbols.into_iter().collect();
            sorted_syms.sort_by_key(|(_, addr)| *addr);
            for (name, addr) in sorted_syms {
                println!("    0x{:08x}  {}", addr, name);
            }

            ExitCode::SUCCESS
        }
    }
}
