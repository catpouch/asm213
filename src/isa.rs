use std::fmt;

use anyhow::bail;

use crate::{MAX_REGS, lexer};

#[derive(Debug)]
pub struct Program(pub Vec<Instruction>);

// note: immediate values are represented here as they would be in the bytecode, not the assembly.
// e.g. ld 8(r0), r1 = 0x1201 = LdOff(off: Imm4(2), rs: Register(0), rd: Register(1))
pub type Imm32 = u32;
pub type Imm8 = u8;
#[derive(Debug)]
pub struct Imm4(u8);
#[derive(Debug, Clone, Copy)]
pub struct Register(pub u8);

#[derive(Debug, Clone)]
pub struct Label {
    pub label: String,
    pub source: lexer::Lexeme
}

// comments indicated signedness of immediate values
#[derive(Debug)]
pub enum Instruction {
    LdImm{imm: Imm32, rd: Register}, // signed
    LdOff{off: Imm4, rs: Register, rd: Register}, // signed
    LdIdx{rs: Register, ri: Register, rd: Register},
    StOff{rs: Register, off: Imm4, rd: Register}, // signed
    StIdx{rs: Register, rd: Register, ri: Register},
    Halt,
    Nop,
    Mov{rs: Register, rd: Register},
    Add{rs: Register, rd: Register},
    And{rs: Register, rd: Register},
    Inc{rd: Register},
    Inca{rd: Register},
    Dec{rd: Register},
    Deca{rd: Register},
    Not{rd: Register},
    Shft{rd: Register, off: Imm8}, // signed
    Br{a: Label},
    Beq{rr: Register, a: Label},
    Bgt{rr: Register, a: Label},
    JLab{a: Label},
    JAdd{a: Imm32}, // unsigned
    JInd{rd: Register, off: Imm8}, // signed
    JDInd{rd: Register, off: Imm8}, // signed
    JDIdx{rd: Register, ri: Register},
    Gpc{off: Imm4, rd: Register}, // unsigned
    Sys{call: Imm8}, // unsigned
    Long(Imm32), // signed
    Label(Label)
}

impl Instruction {
    pub fn get_size(&self) -> u32 {
        match self {
            Self::JLab{ .. } | Self::JAdd{ .. } | Self::LdImm{ .. } => 6,
            Self::Long(..) => 4,
            Self::Label(..) => 0,
            _ => 2
        }
    }
}

impl Imm4 {
    pub fn get_val(&self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for Register {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        if value < MAX_REGS {Ok(Self(value))} else {bail!("Invalid register r{}", value)}
    }
}

impl TryFrom<i64> for Imm4 {
    type Error = anyhow::Error;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value >= -8 && value <= 7 { Ok(Self(value as u8)) } else { bail!("") }
    }
}

impl TryFrom<u32> for Imm4 {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value <= 15 { Ok(Self(value as u8)) } else { bail!("") }
    }
}

impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl Eq for Label {}

impl std::hash::Hash for Label {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.label.hash(state);
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label)?;
        Ok(())
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for instruction in &self.0 {
            write!(f, "{instruction}\n")?;
        }
        Ok(())
    }
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)?;
        Ok(())
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !matches!(self, Instruction::Label(_)) {
            write!(f, "\t")?;
        }
        match self {
            Instruction::LdImm { imm, rd } => write!(f, "ld ${:#x}, {}", imm, rd),
            Instruction::LdOff { off, rs, rd } => write!(f, "ld {}({}), {}", (off.0 as i8) as i16 * 4, rs, rd),
            Instruction::LdIdx { rs, ri, rd } => write!(f, "ld ({},{},4), {}", rs, ri, rd),
            Instruction::StOff { rs, off, rd } => write!(f, "st {}, {}({})", rs, (off.0 as i8) as i16 * 4, rd),
            Instruction::StIdx { rs, rd, ri } => write!(f, "st {}, ({},{},4)", rs, rd, ri),
            Instruction::Halt => write!(f, "halt"),
            Instruction::Nop => write!(f, "nop"),
            Instruction::Mov { rs, rd } => write!(f, "mov {}, {}", rs, rd),
            Instruction::Add { rs, rd } => write!(f, "add {}, {}", rs, rd),
            Instruction::And { rs, rd } => write!(f, "and {}, {}", rs, rd),
            Instruction::Inc { rd } => write!(f, "inc {}", rd),
            Instruction::Inca { rd } => write!(f, "inca {}", rd),
            Instruction::Dec { rd } => write!(f, "dec {}", rd),
            Instruction::Deca { rd } => write!(f, "deca {}", rd),
            Instruction::Not { rd } => write!(f, "not {}", rd),
            Instruction::Shft { rd, off } => {
                let true_off = *off as i8;
                if true_off >= 0 {
                    write!(f, "shl ${}, {}", true_off, rd)
                } else {
                    write!(f, "shr ${}, {}", -true_off, rd)
                }
            },
            Instruction::Br { a } => write!(f, "br {}", a.label),
            Instruction::Beq { rr, a } => write!(f, "beq {}, {}", rr, a.label),
            Instruction::Bgt { rr, a } => write!(f, "bgt {}, {}", rr, a.label),
            Instruction::JLab { a } => write!(f, "j {}", a.label),
            Instruction::JAdd { a } => write!(f, "j {:#x}", a),
            Instruction::JInd { rd, off } => write!(f, "j {}({})", (*off as i8) as i16 * 2, rd),
            Instruction::JDInd { rd, off } => write!(f, "j *{}({})", (*off as i8) as i16 * 4, rd),
            Instruction::JDIdx { rd, ri } => write!(f, "j *({},{},4)", rd, ri),
            Instruction::Gpc { off, rd } => write!(f, "gpc ${}, {}", off.0 as u16 * 2, rd),
            Instruction::Sys { call } => write!(f, "sys ${}", call),
            Instruction::Long(val) => write!(f, ".long {:#x}", val),
            Instruction::Label(label) => write!(f, "{}:", label.label),
        }?;
        Ok(())
    }
}