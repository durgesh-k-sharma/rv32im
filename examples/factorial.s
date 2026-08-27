    .data
    .align 2
msg:
    .asciz "Computed factorial(6) = "

    .text
    .globl _start
_start:
    # Print intro message
    la a0, msg
    li a7, 4
    ecall

    # Compute 6!
    li a0, 6
    call factorial

    # Print integer result
    li a7, 1
    ecall

    # Print newline
    li a0, 10
    li a7, 11 # or ecall
    # Exit with result
    li a0, 0
    li a7, 93
    ecall

# Recursive / loop factorial
factorial:
    li t0, 1 # acc
fact_loop:
    blez a0, fact_done
    mul t0, t0, a0
    addi a0, a0, -1
    j fact_loop
fact_done:
    mv a0, t0
    ret
