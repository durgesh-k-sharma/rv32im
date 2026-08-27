//! Instruction formats, field extraction, and bit packing for RV32.

use crate::Register;

/// Extract opcode (bits 6:0).
#[inline(always)]
pub const fn opcode(inst: u32) -> u32 {
    inst & 0x7f
}

/// Extract rd (bits 11:7).
#[inline(always)]
pub const fn rd(inst: u32) -> Register {
    Register::new(((inst >> 7) & 0x1f) as u8).unwrap()
}

/// Extract funct3 (bits 14:12).
#[inline(always)]
pub const fn funct3(inst: u32) -> u32 {
    (inst >> 12) & 0x7
}

/// Extract rs1 (bits 19:15).
#[inline(always)]
pub const fn rs1(inst: u32) -> Register {
    Register::new(((inst >> 15) & 0x1f) as u8).unwrap()
}

/// Extract rs2 (bits 24:20).
#[inline(always)]
pub const fn rs2(inst: u32) -> Register {
    Register::new(((inst >> 20) & 0x1f) as u8).unwrap()
}

/// Extract funct7 (bits 31:25).
#[inline(always)]
pub const fn funct7(inst: u32) -> u32 {
    (inst >> 25) & 0x7f
}

/// Extract sign-extended I-type immediate (bits 31:20).
#[inline(always)]
pub const fn imm_i(inst: u32) -> i32 {
    (inst as i32) >> 20
}

/// Extract sign-extended S-type immediate (bits 31:25 and 11:7).
#[inline(always)]
pub const fn imm_s(inst: u32) -> i32 {
    let imm11_5 = (inst >> 25) & 0x7f;
    let imm4_0 = (inst >> 7) & 0x1f;
    let raw = (imm11_5 << 5) | imm4_0;
    // Sign-extend 12 bits
    ((raw as i32) << 20) >> 20
}

/// Extract sign-extended B-type immediate.
/// `imm[12]=31, imm[11]=7, imm[10:5]=30:25, imm[4:1]=11:8, imm[0]=0`
#[inline(always)]
pub const fn imm_b(inst: u32) -> i32 {
    let b12 = (inst >> 31) & 0x1;
    let b11 = (inst >> 7) & 0x1;
    let b10_5 = (inst >> 25) & 0x3f;
    let b4_1 = (inst >> 8) & 0x0f;
    let raw = (b12 << 12) | (b11 << 11) | (b10_5 << 5) | (b4_1 << 1);
    // Sign-extend 13 bits
    ((raw as i32) << 19) >> 19
}

/// Extract U-type immediate (bits 31:12 sign extended or as raw 32-bit with lower 12 zeroed).
/// In RV32, U-type immediate is the upper 20 bits shifted into place.
#[inline(always)]
pub const fn imm_u(inst: u32) -> i32 {
    (inst & 0xffff_f000) as i32
}

/// Extract sign-extended J-type immediate.
/// `imm[20]=31, imm[19:12]=19:12, imm[11]=20, imm[10:1]=30:21, imm[0]=0`
#[inline(always)]
pub const fn imm_j(inst: u32) -> i32 {
    let b20 = (inst >> 31) & 0x1;
    let b19_12 = (inst >> 12) & 0xff;
    let b11 = (inst >> 20) & 0x1;
    let b10_1 = (inst >> 21) & 0x3ff;
    let raw = (b20 << 20) | (b19_12 << 12) | (b11 << 11) | (b10_1 << 1);
    // Sign-extend 21 bits
    ((raw as i32) << 11) >> 11
}

/// Pack R-type instruction.
#[inline(always)]
pub const fn pack_r(
    opcode: u32,
    funct3: u32,
    funct7: u32,
    rd: Register,
    rs1: Register,
    rs2: Register,
) -> u32 {
    (funct7 << 25)
        | ((rs2.num() as u32) << 20)
        | ((rs1.num() as u32) << 15)
        | (funct3 << 12)
        | ((rd.num() as u32) << 7)
        | (opcode & 0x7f)
}

/// Pack I-type instruction.
#[inline(always)]
pub const fn pack_i(opcode: u32, funct3: u32, rd: Register, rs1: Register, imm: i32) -> u32 {
    let imm12 = (imm as u32) & 0xfff;
    (imm12 << 20)
        | ((rs1.num() as u32) << 15)
        | (funct3 << 12)
        | ((rd.num() as u32) << 7)
        | (opcode & 0x7f)
}

/// Pack S-type instruction.
#[inline(always)]
pub const fn pack_s(opcode: u32, funct3: u32, rs1: Register, rs2: Register, imm: i32) -> u32 {
    let imm12 = (imm as u32) & 0xfff;
    let imm11_5 = (imm12 >> 5) & 0x7f;
    let imm4_0 = imm12 & 0x1f;
    (imm11_5 << 25)
        | ((rs2.num() as u32) << 20)
        | ((rs1.num() as u32) << 15)
        | (funct3 << 12)
        | (imm4_0 << 7)
        | (opcode & 0x7f)
}

/// Pack B-type instruction.
#[inline(always)]
pub const fn pack_b(opcode: u32, funct3: u32, rs1: Register, rs2: Register, imm: i32) -> u32 {
    let imm13 = (imm as u32) & 0x1fff;
    let b12 = (imm13 >> 12) & 0x1;
    let b11 = (imm13 >> 11) & 0x1;
    let b10_5 = (imm13 >> 5) & 0x3f;
    let b4_1 = (imm13 >> 1) & 0x0f;
    (b12 << 31)
        | (b10_5 << 25)
        | ((rs2.num() as u32) << 20)
        | ((rs1.num() as u32) << 15)
        | (funct3 << 12)
        | (b4_1 << 8)
        | (b11 << 7)
        | (opcode & 0x7f)
}

/// Pack U-type instruction.
#[inline(always)]
pub const fn pack_u(opcode: u32, rd: Register, imm: i32) -> u32 {
    ((imm as u32) & 0xffff_f000) | ((rd.num() as u32) << 7) | (opcode & 0x7f)
}

/// Pack J-type instruction.
#[inline(always)]
pub const fn pack_j(opcode: u32, rd: Register, imm: i32) -> u32 {
    let imm21 = (imm as u32) & 0x1f_ffff;
    let b20 = (imm21 >> 20) & 0x1;
    let b19_12 = (imm21 >> 12) & 0xff;
    let b11 = (imm21 >> 11) & 0x1;
    let b10_1 = (imm21 >> 1) & 0x3ff;
    (b20 << 31)
        | (b10_1 << 21)
        | (b11 << 20)
        | (b19_12 << 12)
        | ((rd.num() as u32) << 7)
        | (opcode & 0x7f)
}
