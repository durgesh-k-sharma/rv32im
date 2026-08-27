    .data
    .align 2
msg:
    .asciz "Fibonacci(10) = "

    .text
    .globl _start
_start:
    # Print prefix string
    la a0, msg
    li a7, 4
    ecall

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
    # Print result integer (55)
    mv a0, t0
    li a7, 1
    ecall

    # Exit 0
    li a0, 0
    li a7, 93
    ecall
