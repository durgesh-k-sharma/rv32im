//! End-to-End Assemble-and-Run Integration Tests.

use rv_asm::assemble;
use rv_sim::{ElfLoader, Memory, MockSyscallHandler, Simulator, StepOutcome};

#[test]
fn test_e2e_fibonacci() {
    let src = r#"
        .text
        .globl _start
    _start:
        li a0, 10       # N = 10
        li t0, 0        # fib(0)
        li t1, 1        # fib(1)
        li t2, 0        # counter i = 0

    fib_loop:
        bge t2, a0, fib_done
        add t3, t0, t1   # next = t0 + t1
        mv t0, t1        # t0 = t1
        mv t1, t3        # t1 = next
        addi t2, t2, 1   # i++
        j fib_loop

    fib_done:
        # fib(10) is in t0 = 55
        mv a0, t0
        li a7, 93        # exit(a0)
        ecall
    "#;

    let elf_bytes = assemble(src).expect("Assembly failed");
    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("ELF load failed");

    let mut sim = Simulator::new(memory);
    sim.set_entry_point(loaded.entry_point);

    let outcome = sim.run(Some(1000)).expect("Simulation failed");
    assert_eq!(outcome, StepOutcome::Halted { exit_code: 55 });
}

#[test]
fn test_e2e_factorial_mul() {
    let src = r#"
        .text
        .globl _start
    _start:
        li a0, 5        # n = 5
        li a1, 1        # acc = 1

    fact_loop:
        blez a0, fact_done
        mul a1, a1, a0  # acc *= n
        addi a0, a0, -1 # n--
        j fact_loop

    fact_done:
        mv a0, a1       # 5! = 120
        li a7, 93
        ecall
    "#;

    let elf_bytes = assemble(src).expect("Assembly failed");
    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("ELF load failed");

    let mut sim = Simulator::new(memory);
    sim.set_entry_point(loaded.entry_point);

    let outcome = sim.run(Some(1000)).expect("Simulation failed");
    assert_eq!(outcome, StepOutcome::Halted { exit_code: 120 });
}

#[test]
fn test_e2e_bubble_sort_memory() {
    let src = r#"
        .data
    array:
        .word 45, 12, 89, 34, 7, 23
    len:
        .word 6

        .text
        .globl _start
    _start:
        la s0, array     # pointer to array
        la s1, len
        lw s1, 0(s1)     # n = 6

        li t0, 0         # i = 0
    outer_loop:
        bge t0, s1, sort_done
        li t1, 0         # j = 0
        sub t2, s1, t0
        addi t2, t2, -1  # limit = n - i - 1

    inner_loop:
        bge t1, t2, next_outer

        # load array[j] and array[j+1]
        slli t3, t1, 2
        add t3, s0, t3
        lw a0, 0(t3)     # a0 = array[j]
        lw a1, 4(t3)     # a1 = array[j+1]

        # if array[j] <= array[j+1] skip swap
        ble a0, a1, no_swap

        # swap
        sw a1, 0(t3)
        sw a0, 4(t3)

    no_swap:
        addi t1, t1, 1
        j inner_loop

    next_outer:
        addi t0, t0, 1
        j outer_loop

    sort_done:
        # verify first element is 7, last is 89
        lw a0, 0(s0)     # 7
        lw a1, 20(s0)    # 89
        add a0, a0, a1   # 7 + 89 = 96
        li a7, 93
        ecall
    "#;

    let elf_bytes = assemble(src).expect("Assembly failed");
    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("ELF load failed");

    let mut sim = Simulator::new(memory);
    sim.set_entry_point(loaded.entry_point);

    let outcome = sim.run(Some(10000)).expect("Simulation failed");
    assert_eq!(outcome, StepOutcome::Halted { exit_code: 96 });
}

#[test]
fn test_e2e_syscall_io() {
    let src = r#"
        .data
    greeting:
        .asciz "Answer: "

        .text
        .globl _start
    _start:
        # print "Answer: "
        la a0, greeting
        li a7, 4
        ecall

        # print 42
        li a0, 42
        li a7, 1
        ecall

        # exit 0
        li a0, 0
        li a7, 93
        ecall
    "#;

    let elf_bytes = assemble(src).expect("Assembly failed");
    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("ELF load failed");

    let mock_io = MockSyscallHandler::new();
    let mut sim = Simulator::with_syscall_handler(memory, mock_io);
    sim.set_entry_point(loaded.entry_point);

    let outcome = sim.run(Some(1000)).expect("Simulation failed");
    assert_eq!(outcome, StepOutcome::Halted { exit_code: 0 });
    assert_eq!(sim.syscall_handler.stdout_as_string(), "Answer: 42");
}

#[test]
fn test_e2e_function_call_ret() {
    let src = r#"
        .text
        .globl _start
    _start:
        li a0, 15
        li a1, 27
        call add_two
        # result is in a0 (42)
        li a7, 93
        ecall

    add_two:
        add a0, a0, a1
        ret
    "#;

    let elf_bytes = assemble(src).expect("Assembly failed");
    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("ELF load failed");

    let mut sim = Simulator::new(memory);
    sim.set_entry_point(loaded.entry_point);

    let outcome = sim.run(Some(1000)).expect("Simulation failed");
    assert_eq!(outcome, StepOutcome::Halted { exit_code: 42 });
}
