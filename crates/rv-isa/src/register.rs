//! RISC-V 32-bit integer register definitions (x0..x31) and ABI names.

use crate::error::RegisterParseError;
use std::fmt;
use std::str::FromStr;

/// A RISC-V 32-bit integer register index (0..=31).
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Register(u8);

impl Register {
    pub const ZERO: Register = Register(0);
    pub const RA: Register = Register(1);
    pub const SP: Register = Register(2);
    pub const GP: Register = Register(3);
    pub const TP: Register = Register(4);
    pub const T0: Register = Register(5);
    pub const T1: Register = Register(6);
    pub const T2: Register = Register(7);
    pub const S0: Register = Register(8);
    pub const FP: Register = Register(8);
    pub const S1: Register = Register(9);
    pub const A0: Register = Register(10);
    pub const A1: Register = Register(11);
    pub const A2: Register = Register(12);
    pub const A3: Register = Register(13);
    pub const A4: Register = Register(14);
    pub const A5: Register = Register(15);
    pub const A6: Register = Register(16);
    pub const A7: Register = Register(17);
    pub const S2: Register = Register(18);
    pub const S3: Register = Register(19);
    pub const S4: Register = Register(20);
    pub const S5: Register = Register(21);
    pub const S6: Register = Register(22);
    pub const S7: Register = Register(23);
    pub const S8: Register = Register(24);
    pub const S9: Register = Register(25);
    pub const S10: Register = Register(26);
    pub const S11: Register = Register(27);
    pub const T3: Register = Register(28);
    pub const T4: Register = Register(29);
    pub const T5: Register = Register(30);
    pub const T6: Register = Register(31);

    /// Creates a new `Register` if `num <= 31`.
    pub const fn new(num: u8) -> Option<Self> {
        if num < 32 {
            Some(Register(num))
        } else {
            None
        }
    }

    /// Returns the raw register index `0..=31`.
    #[inline]
    pub const fn num(self) -> u8 {
        self.0
    }

    /// Returns the standard ABI name for this register (e.g. `zero`, `ra`, `sp`, `a0`).
    pub const fn abi_name(self) -> &'static str {
        match self.0 {
            0 => "zero",
            1 => "ra",
            2 => "sp",
            3 => "gp",
            4 => "tp",
            5 => "t0",
            6 => "t1",
            7 => "t2",
            8 => "s0",
            9 => "s1",
            10 => "a0",
            11 => "a1",
            12 => "a2",
            13 => "a3",
            14 => "a4",
            15 => "a5",
            16 => "a6",
            17 => "a7",
            18 => "s2",
            19 => "s3",
            20 => "s4",
            21 => "s5",
            22 => "s6",
            23 => "s7",
            24 => "s8",
            25 => "s9",
            26 => "s10",
            27 => "s11",
            28 => "t3",
            29 => "t4",
            30 => "t5",
            31 => "t6",
            _ => unreachable!(),
        }
    }
}

impl TryFrom<u8> for Register {
    type Error = RegisterParseError;

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        Register::new(val).ok_or(RegisterParseError::OutOfRange(val as u32))
    }
}

impl TryFrom<u32> for Register {
    type Error = RegisterParseError;

    fn try_from(val: u32) -> Result<Self, Self::Error> {
        if val < 32 {
            Ok(Register(val as u8))
        } else {
            Err(RegisterParseError::OutOfRange(val))
        }
    }
}

impl From<Register> for u8 {
    #[inline]
    fn from(r: Register) -> Self {
        r.0
    }
}

impl From<Register> for usize {
    #[inline]
    fn from(r: Register) -> Self {
        r.0 as usize
    }
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.abi_name())
    }
}

impl fmt::Debug for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "x{}({})", self.0, self.abi_name())
    }
}

impl FromStr for Register {
    type Err = RegisterParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        // Check numeric form x0..x31
        if let Some(stripped) = s.strip_prefix('x') {
            if let Ok(num) = stripped.parse::<u32>() {
                return Register::try_from(num);
            }
        }
        // Check ABI names
        let reg = match s {
            "zero" => Register::ZERO,
            "ra" => Register::RA,
            "sp" => Register::SP,
            "gp" => Register::GP,
            "tp" => Register::TP,
            "t0" => Register::T0,
            "t1" => Register::T1,
            "t2" => Register::T2,
            "s0" | "fp" => Register::S0,
            "s1" => Register::S1,
            "a0" => Register::A0,
            "a1" => Register::A1,
            "a2" => Register::A2,
            "a3" => Register::A3,
            "a4" => Register::A4,
            "a5" => Register::A5,
            "a6" => Register::A6,
            "a7" => Register::A7,
            "s2" => Register::S2,
            "s3" => Register::S3,
            "s4" => Register::S4,
            "s5" => Register::S5,
            "s6" => Register::S6,
            "s7" => Register::S7,
            "s8" => Register::S8,
            "s9" => Register::S9,
            "s10" => Register::S10,
            "s11" => Register::S11,
            "t3" => Register::T3,
            "t4" => Register::T4,
            "t5" => Register::T5,
            "t6" => Register::T6,
            _ => return Err(RegisterParseError::UnknownRegister(s.to_string())),
        };
        Ok(reg)
    }
}
