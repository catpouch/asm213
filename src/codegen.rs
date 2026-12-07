use std::collections::HashMap;

use anyhow::{Context, Result, anyhow};

use crate::{At, bail_at, isa::{self, Label}};

pub struct Codegen {
    program: isa::Program,
    label_table: HashMap<Label, u32>, // hehe
    address: u32,
    bytes: Vec<u8>,
    byte_buf: u8,
    buf_half: bool // false = first nibble, true = second nibble
}

pub struct CodegenOutput {
    pub bytes: Vec<u8>,
    pub label_table: HashMap<Label, u32>
}

impl Codegen {
    pub fn new(program: isa::Program) -> Self {
        Self {
            program,
            label_table: HashMap::new(),
            address: 0,
            bytes: Vec::new(),
            byte_buf: 0,
            buf_half: false
        }
    }

    fn scan_labels(&mut self) -> Result<()> {
        for instruction in &self.program.0 {
            if let isa::Instruction::Label(label) = instruction {
                if self.label_table.insert(label.clone(), self.address) != None {
                    bail_at!(label.source, "Duplicate label '{label}'");
                }
            }
            self.address += instruction.get_size();
        }
        self.address = 0;
        Ok(())
    }

    fn get_label_addr(&self, label: &Label) -> Result<u32> {
        self.label_table.get(label).copied().ok_or_else(|| anyhow!("No such label '{label}'")).at(label.source)
    }

    fn get_label_offset(&self, label: &Label) -> Result<u8> {
        let address = self.get_label_addr(label)?;
        let offset: i8 = ((address as i64 - self.address as i64) / 2).try_into().with_context(|| format!("Branch at address {:#010x} is too far from label '{label}' at address {:#010x}", self.address, address)).at(label.source)?;
        Ok(offset as u8)
    }

    fn write_nibble(&mut self, nibble: u8) {
        let shifted_nibble = if !self.buf_half {nibble << 4} else {nibble};
        self.byte_buf |= shifted_nibble;
        if self.buf_half {
            self.bytes.push(self.byte_buf);
            self.byte_buf = 0;
        }
        self.buf_half = !self.buf_half;
    }

    fn write_byte(&mut self, byte: u8) {
        self.bytes.push(byte);
    }

    fn write_reg(&mut self, reg: isa::Register) {
        self.write_nibble(reg.0);
    }

    fn write_imm4(&mut self, imm: isa::Imm4) {
        self.write_nibble(imm.get_val());
    }

    fn write_imm32(&mut self, imm: isa::Imm32) {
        self.write_byte(((imm & 0xff000000) >> 24) as u8);
        self.write_byte(((imm & 0xff0000) >> 16) as u8);
        self.write_byte(((imm & 0xff00) >> 8) as u8);
        self.write_byte((imm & 0xff) as u8);
    }

    pub fn generate(mut self) -> Result<CodegenOutput> {
        self.scan_labels()?;

        for instruction in std::mem::take(&mut self.program.0) {
            use isa::Instruction::*;

            self.address += instruction.get_size();

            match instruction {
                LdImm { imm, rd } => {
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                    self.write_byte(0x00);
                    self.write_imm32(imm);
                },
                LdOff { off, rs, rd } => {
                    self.write_nibble(0x1);
                    self.write_imm4(off);
                    self.write_reg(rs);
                    self.write_reg(rd);
                },
                LdIdx { rs, ri, rd } => {
                    self.write_nibble(0x2);
                    self.write_reg(rs);
                    self.write_reg(ri);
                    self.write_reg(rd);
                },
                StOff { rs, off, rd } => {
                    self.write_nibble(0x3);
                    self.write_reg(rs);
                    self.write_imm4(off);
                    self.write_reg(rd);
                },
                StIdx { rs, rd, ri } => {
                    self.write_nibble(0x4);
                    self.write_reg(rs);
                    self.write_reg(rd);
                    self.write_reg(ri);
                },
                Halt => {
                    self.write_byte(0xF0);
                    self.write_byte(0x00);
                },
                Nop => {
                    self.write_byte(0xFF);
                    self.write_byte(0x00);
                },
                Mov { rs, rd } => {
                    self.write_byte(0x60);
                    self.write_reg(rs);
                    self.write_reg(rd);
                },
                Add { rs, rd } => {
                    self.write_byte(0x61);
                    self.write_reg(rs);
                    self.write_reg(rd);
                },
                And { rs, rd } => {
                    self.write_byte(0x62);
                    self.write_reg(rs);
                    self.write_reg(rd);
                },
                Inc { rd } => {
                    self.write_byte(0x63);
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                },
                Inca { rd } => {
                    self.write_byte(0x64);
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                },
                Dec { rd } => {
                    self.write_byte(0x65);
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                },
                Deca { rd } => {
                    self.write_byte(0x66);
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                },
                Not { rd } => {
                    self.write_byte(0x67);
                    self.write_nibble(0x0);
                    self.write_reg(rd);
                },
                Shft { rd, off } => {
                    self.write_nibble(0x7);
                    self.write_reg(rd);
                    self.write_byte(off);
                },
                Br { a } => {
                    self.write_byte(0x80);
                    self.write_byte(self.get_label_offset(&a)?);
                },
                Beq { rr, a } => {
                    self.write_nibble(0x9);
                    self.write_reg(rr);
                    self.write_byte(self.get_label_offset(&a)?);
                },
                Bgt { rr, a } => {
                    self.write_nibble(0xA);
                    self.write_reg(rr);
                    self.write_byte(self.get_label_offset(&a)?);
                },
                JLab { a } => {
                    self.write_byte(0xB0);
                    self.write_byte(0x00);
                    self.write_imm32(self.get_label_addr(&a)?);
                },
                JAdd { a } => {
                    self.write_byte(0xB0);
                    self.write_byte(0x00);
                    self.write_imm32(a);
                },
                JInd { rd, off } => {
                    self.write_nibble(0xC);
                    self.write_reg(rd);
                    self.write_byte(off);
                },
                JDInd { rd, off } => {
                    self.write_nibble(0xD);
                    self.write_reg(rd);
                    self.write_byte(off);
                },
                JDIdx { rd, ri } => {
                    self.write_nibble(0xE);
                    self.write_reg(rd);
                    self.write_reg(ri);
                    self.write_nibble(0x0);
                },
                Gpc { off, rd } => {
                    self.write_byte(0x6F);
                    self.write_imm4(off);
                    self.write_reg(rd);
                },
                Sys { call } => {
                    self.write_byte(0xF1);
                    self.write_byte(call);
                },
                Long(val) => {
                    self.write_imm32(val);
                },
                Label(_) => {}
            }
        }

        Ok(CodegenOutput {
            bytes: self.bytes,
            label_table: self.label_table
        })
    }
}