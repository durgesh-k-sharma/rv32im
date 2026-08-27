# RV32IM Assembler & Instruction-Set Simulator (ISS)

A high-performance, strictly verified RISC-V 32-bit (RV32IM) assembler and instruction-set simulator implemented from scratch in Rust with zero unsafe code (`#![deny(unsafe_code)]`).

---

## Features

- **Total ISA Verification**: 100% compliant with the official RISC-V Unprivileged ISA Specification (v2.1) for RV32I base instructions and RV32M integer multiplication/division extension.
- **Pure & Total Decoder**: Non-panicking `decode` and pure `encode` functions, validated via property-based fuzzing with `proptest`.
- **Two-Pass Assembler**: Full expression resolution, labels, high-frequency pseudo-instructions, and rich compiler diagnostics (`codespan-reporting`).
- **Native ELF32 Generator**: Generates standards-compliant ELF32 executables (`ET_EXEC`, `EM_RISCV = 243`) inspectable with standard GNU binutils (`readelf`, `objdump`).
- **Safe Memory & Simulation**: Configurable bounds-checked 4 KiB paged memory model with zero unsafe memory operations.
- **Architectural Edge Case Correctness**: Strict compliance on division-by-zero and signed integer overflow (`INT_MIN / -1`) without host panics or CPU traps.
- **Pluggable Syscalls**: Supports RARS/Linux unprivileged syscalls (`print_int`, `print_string`, `read_int`, `exit`) and test mock I/O.
- **Official Conformance Suite**: Built-in test harness executing official `riscv-tests` (`rv32ui` and `rv32um`) using `tohost` communication.
- **Interactive Debugger**: Full REPL with single-stepping, symbol & address breakpoints, register dumps, and memory examination.

---

## Workspace Architecture

```
rv32im/
├── Cargo.toml                       # Workspace root manifest
├── crates/
│   ├── rv-isa/                      # ISA definitions: registers, instruction enum, encode/decode
│   ├── rv-asm/                      # Assembler: lexer, parser, symbol table, codegen, ELF32 writer
│   ├── rv-sim/                      # Simulator: CPU state, paged memory, execution engine, syscalls, tohost
│   └── rv-cli/                      # CLI binary tying assembler, simulator, and debugger together
├── examples/                        # Example assembly programs
│   ├── factorial.s                  # Recursive/iterative factorial with multiplication
│   ├── fibonacci.s                  # Fibonacci sequence computation with string & int printing
│   └── bubble_sort.s                # In-memory array sorting with load/store and branches
├── .github/workflows/ci.yml         # GitHub Actions CI pipeline
└── README.md
```

### Crate Breakdown

| Crate | Purpose | Dependencies |
|---|---|---|
| [`rv-isa`](crates/rv-isa) | Core ISA definitions, bit manipulation, pure encoder/decoder, register mappings | `thiserror`, `proptest` (dev) |
| [`rv-asm`](crates/rv-asm) | Lexer, parser, AST, pseudo-instruction expander, symbol table, ELF32 writer | `rv-isa`, `codespan-reporting`, `thiserror`, `object` (dev) |
| [`rv-sim`](crates/rv-sim) | Execution engine, safe paged memory model, syscall handler, tohost harness | `rv-isa`, `object`, `thiserror`, `rv-asm` (dev) |
| [`rv-cli`](crates/rv-cli) | Unified command-line interface & interactive REPL debugger | `rv-isa`, `rv-asm`, `rv-sim`, `clap` |

---

## Quick Start

### 1. Build Workspace

```bash
cargo build --release
```

### 2. Run Test Suite

```bash
# Run all unit, property, integration, and conformance tests
cargo test --all
```

---

## CLI Usage

The `rv-cli` binary provides commands for assembling, executing, inspecting, and debugging RISC-V programs.

### Assemble (`asm`)

Assembles a `.s` source file into a standard ELF32 executable:

```bash
cargo run -p rv-cli -- asm examples/factorial.s -o factorial.elf
```

### Inspect ELF (`info`)

Inspects entry point, segment layout, and symbol tables:

```bash
cargo run -p rv-cli -- info factorial.elf
```

Output:
```text
ELF32 Binary Information: "factorial.elf"
  Entry Point: 0x00400000
  Symbols (5 total):
    0x00400000  _start
    0x00400034  factorial
    0x00400038  fact_loop
    0x00400048  fact_done
    0x00800000  msg
```

You can also use standard system tools:
```bash
readelf -h factorial.elf
readelf -l factorial.elf
readelf -s factorial.elf
```

### Run (`run`)

Executes an ELF executable in the simulator:

```bash
cargo run -p rv-cli -- run factorial.elf
# Output: Computed factorial(6) = 720
```

Run in official conformance test mode:
```bash
cargo run -p rv-cli -- run test.elf --conformance
```

### Interactive Debugger (`debug`)

Launch the interactive debugger:

```bash
cargo run -p rv-cli -- debug factorial.elf
```

Available debugger commands:
- `step`, `s` — Execute one instruction and inspect next state
- `continue`, `c` — Run until breakpoint, ebreak, or exit
- `break`, `b <addr|symbol>` — Set breakpoint by address or label
- `delete`, `d [addr]` — Delete a breakpoint (or all breakpoints)
- `regs`, `r` — Dump all 32 integer registers + PC
- `x <addr> [count]` — Examine memory words at address
- `help`, `h` — Show help
- `quit`, `q` — Exit debugger

---

## ISA Scope & Supported Instructions

### RV32I Base Integer

- **Arithmetic / Logic**: `add`, `sub`, `sll`, `slt`, `sltu`, `xor`, `srl`, `sra`, `or`, `and`
- **Immediate Forms**: `addi`, `slti`, `sltiu`, `xori`, `ori`, `andi`, `slli`, `srli`, `srai`
- **Upper Immediate**: `lui`, `auipc`
- **Jumps & Branches**: `jal`, `jalr`, `beq`, `bne`, `blt`, `bge`, `bltu`, `bgeu`
- **Memory Loads & Stores**: `lb`, `lh`, `lw`, `lbu`, `lhu`, `sb`, `sh`, `sw`
- **System & Control**: `ecall`, `ebreak`, `fence`, `fence.i`

### RV32M Extension

- **Multiplication**: `mul`, `mulh`, `mulhsu`, `mulhu`
- **Division & Remainder**: `div`, `divu`, `rem`, `remu`

#### Division Edge Case Semantics

| Condition | Dividend | Divisor | `div` / `rem` Result | `divu` / `remu` Result |
|---|---|---|---|---|
| Division by Zero | `x` | `0` | quotient = `-1`, remainder = `x` | quotient = `0xFFFFFFFF`, remainder = `x` |
| Signed Overflow | `INT_MIN` (`-2^31`) | `-1` | quotient = `INT_MIN`, remainder = `0` | N/A |

### Supported Directives

| Directive | Purpose |
|---|---|
| `.text` | Switch to executable code section |
| `.data` | Switch to initialized data section |
| `.bss` | Switch to uninitialized data section |
| `.word <expr1>, <expr2>, ...` | Emit 32-bit word(s) |
| `.half <expr1>, <expr2>, ...` | Emit 16-bit halfword(s) |
| `.byte <expr1>, <expr2>, ...` | Emit 8-bit byte(s) |
| `.asciz` / `.string` | Emit null-terminated string |
| `.ascii` | Emit string without trailing null |
| `.globl` / `.global` | Export symbol in ELF symbol table |
| `.align <n>` | Align current section offset |
| `.equ` / `.set` / `NAME = VAL` | Define symbolic constant |
| `.zero` / `.space <n>` | Reserve zeroed byte buffer |

### Supported Pseudo-Instructions

`li`, `la`, `mv`, `nop`, `not`, `neg`, `seqz`, `snez`, `sltz`, `sgtz`, `beqz`, `bnez`, `blez`, `bgez`, `bltz`, `bgtz`, `ble`, `bgt`, `bleu`, `bgtu`, `j`, `jr`, `ret`, `call`, `tail`.

---

## Syscall Table (`ecall`)

| Register `a7` | Name | Arguments | Behavior |
|---|---|---|---|
| `1` | `print_int` | `a0` = signed integer | Prints integer to stdout |
| `4` | `print_string` | `a0` = address of null-terminated string | Prints string to stdout |
| `5` | `read_int` | — | Reads integer from stdin into `a0` |
| `93` / `10` / `17` | `exit` | `a0` = exit code | Terminates simulation with code `a0` |

---

## Engineering Quality & CI

- **No Unsafe Code**: `#![deny(unsafe_code)]` enforced at the crate root of all crates.
- **Formatting**: Checked with `cargo fmt --check`.
- **Linting**: Strict `cargo clippy --all-targets --all-features -- -D warnings`.
- **Documentation**: Built with `cargo doc --no-deps` with zero warnings.
- **Automated CI**: GitHub Actions workflow running formatting, clippy, unit tests, integration tests, and conformance tests.

---

## License

Dual-licensed under either:
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
