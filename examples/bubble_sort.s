    .data
    .align 2
msg:
    .asciz "Sorted array sum (first + last) = "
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
    # Print label
    la a0, msg
    li a7, 4
    ecall

    # verify first element is 7, last is 89: 7 + 89 = 96
    lw a0, 0(s0)
    lw a1, 20(s0)
    add a0, a0, a1
    li a7, 1
    ecall

    li a0, 0
    li a7, 93
    ecall
