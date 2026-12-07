use crate::lexer::{Token, TokenType, TokenType::*};
use crate::isa::{self, Instruction};
use anyhow::{Context, Result, bail};

pub struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    current: usize,
    instructions: Vec<Instruction>
}

enum RawImm {
    Hex(u32),
    Dec(i64)
}

fn oob(value: &RawImm, bits: u8, signed: bool) -> String {
    let casted = match value {
        RawImm::Dec(val) => *val,
        RawImm::Hex(val) => (*val) as i64
    };
    format!("Immediate operand '{casted}' out of bounds for {bits}-bit {}signed value", if signed {""} else {"un"})
}

impl RawImm {
    fn try_into_imm32(self, signed: bool) -> Result<isa::Imm32> {
        let err = || oob(&self, 32, signed);
        Ok(match self {
            RawImm::Hex(val) => val,
            RawImm::Dec(val) => {
                if signed {
                    let truncated: i32 = val.try_into().with_context(err)?;
                    truncated as u32
                } else {
                    val.try_into().with_context(err)?
                }
            },
        })
    }

    fn try_into_imm8(self, signed: bool) -> Result<isa::Imm8> {
        let err = || oob(&self, 8, signed);
        Ok(match self {
            RawImm::Hex(val) => {
                val.try_into().with_context(err)?
            },
            RawImm::Dec(val) => {
                if signed {
                    let truncated: i8 = val.try_into().with_context(err)?;
                    truncated as u8
                } else {
                    val.try_into().with_context(err)?
                }
            },
        })
    }

    fn try_into_imm4(self, signed: bool) -> Result<isa::Imm4> {
        let err = || oob(&self, 4, signed);
        Ok(match self {
            RawImm::Hex(val) => {
                val.try_into().with_context(err)?
            },
            RawImm::Dec(val) => {
                if signed {
                    val.try_into().with_context(err)?
                } else {
                    let truncated: u32 = val.try_into().with_context(err)?;
                    truncated.try_into().with_context(err)?
                }
            }
        })
    }

    fn scale(mut self, factor: u8) -> Result<Self> {
        match &mut self {
            RawImm::Hex(val) => {
                if *val % factor as u32 != 0 { bail!("Immediate operand '{val}' is not a multiple of {factor}"); }
                *val /= factor as u32;
            },
            RawImm::Dec(val) => {
                if *val % factor as i64 != 0 { bail!("Immediate operand '{val}' is not a multiple of {factor}"); }
                *val /= factor as i64;
            }
        }
        Ok(self)
    }
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str, tokens: Vec<Token>) -> Result<Self> {
        if !source.is_ascii() {
            bail!("Input string contains non-ASCII characters!");
        }
        Ok(Self {
            source,
            tokens,
            current: 0,
            instructions: Vec::new()
        })
    }

    fn at_end(&self) -> bool {
        self.current == self.tokens.len()
    }

    fn advance(&mut self) -> Result<Token> {
        if self.at_end() {
            bail!("Out of tokens!");
        }
        let token = self.tokens[self.current];
        self.current += 1;
        Ok(token)
    }

    fn expect(&mut self, token: TokenType) -> Result<Token> {
        let found = self.advance()?;
        if found.kind == token { Ok(found) } else {
            bail!("Expected '{:?}', found '{:?}'", token, found.kind);
        }
    }

    fn optional(&mut self, token: TokenType) -> Option<Token> {
        let next = self.peek().ok()?;
        if next.kind == token { self.advance().ok()?; Some(next) } else { None }
    }

    fn peek(&self) -> Result<Token> {
        if self.at_end() {
            bail!("Out of tokens!");
        }
        Ok(self.tokens[self.current])
    }

    fn peek_two(&self) -> Result<Token> {
        if self.at_end() {
            bail!("Out of tokens!");
        }
        Ok(self.tokens[self.current + 1])
    }

    fn parse_imm_token(&self, token: Token) -> Result<RawImm> {
        let lexeme = token.get_str(&self.source);
        Ok(if lexeme.starts_with("0x") {
            RawImm::Hex(u32::from_str_radix(&lexeme[2..], 16)?)
        } else {
            RawImm::Dec(lexeme.parse()?)
        })
    }

    fn parse_imm(&mut self) -> Result<RawImm> {
        let token = self.expect(Immediate)?;
        self.parse_imm_token(token)
    }

    // fn parse_imm_i32(&mut self) -> Result<i32> {
    //     let token = self.expect(Immediate)?;
    //     Ok(self.parse_imm_token(token)? as i32)

    //     // let lexeme = token.get_str(&self.source);
    //     // if lexeme.starts_with("0x") {
    //     //     Ok(u32::from_str_radix(&lexeme[2..], 16)? as i32)
    //     // } else {
    //     //     Ok(lexeme.parse()?)
    //     // }
    // }

    // fn parse_imm_u32(&mut self) -> Result<u32> {
    //     let token = self.expect(Immediate)?;
    //     let lexeme = token.get_str(&self.source);
    //     if lexeme.starts_with("0x") {
    //         Ok(u32::from_str_radix(&lexeme[2..], 16)?)
    //     } else {
    //         Ok(lexeme.parse()?)
    //     }
    // }

    fn parse_reg(&mut self) -> Result<isa::Register> {
        let token = self.expect(Register)?;
        let lexeme = &token.get_str(self.source)[1..];
        lexeme.parse::<u8>()?.try_into()
    }

    fn parse_label(&mut self) -> Result<isa::Label> {
        let token = self.expect(Label)?;
        Ok(isa::Label {
            label: token.get_str(self.source).to_string(),
            source: token.lexeme
        })
    }

    fn parse_long(&mut self) -> Result<Instruction> {
        let val = self.parse_imm()?.try_into_imm32(true)?;
        Ok(Instruction::Long(val))
    }

    fn parse_load(&mut self) -> Result<Instruction> {
        Ok(if let Dollar = self.peek()?.kind {
            self.advance()?;
            let imm = self.parse_imm()?.try_into_imm32(true)?;
            self.expect(Comma)?;
            let rd = self.parse_reg()?;
            Instruction::LdImm { imm, rd }
        } else {
            let imm_token = self.optional(Immediate);
            self.expect(LeftParen)?;
            let rs = self.parse_reg()?;
            let next = self.advance()?;
            match next.kind {
                Comma => {
                    if let Some(_) = imm_token { bail!("Offset not allowed on indexed load"); }
                    let ri = self.parse_reg()?;
                    self.expect(Comma)?;
                    let bullshit = self.expect(Immediate)?.get_str(self.source);
                    if bullshit != "4" { bail!("Expected '4', found '{bullshit}'"); }
                    self.expect(RightParen)?;
                    self.expect(Comma)?;
                    let rd = self.parse_reg()?;
                    Instruction::LdIdx { rs, ri, rd }
                },
                RightParen => {
                    let off = if let Some(token) = imm_token {
                        self.parse_imm_token(token)?.scale(4)?.try_into_imm4(true)?
                    } else { 0u32.try_into()? };
                    self.expect(Comma)?;
                    let rd = self.parse_reg()?;
                    Instruction::LdOff { off, rs, rd }
                },
                _ => bail!("Expected offset or indexed load, found token '{}'", next.get_str(self.source))
            }
        })
        // Ok(match token.kind {
        //     Dollar => {
        //         self.advance()?;
        //         let imm = self.parse_signed_imm()? as u32;
        //         self.expect(Comma)?;
        //         let rd = self.parse_reg()?;
        //         Instruction::LdImm { imm, rd }
        //     },
        //     Immediate => {
        //         let imm = self.parse_signed_imm()?;
        //         if imm % 4 != 0 { bail!("Load offset is not a multiple of 4") }
        //         let off: isa::Imm4 = (imm / 4).try_into()?;
        //         self.expect(LeftParen)?;
        //         let rs = self.parse_reg()?;
        //         self.expect(RightParen)?;
        //         self.expect(Comma)?;
        //         let rd = self.parse_reg()?;
        //         Instruction::LdOff { off, rs, rd }
        //     },
        //     LeftParen => {
        //         self.advance()?;
        //         let rs = self.parse_reg()?;
        //         self.expect(Comma)?;
        //         let ri = self.parse_reg()?;
        //         self.expect(Comma)?;
        //         let bullshit = self.expect(Immediate)?.get_str(self.source);
        //         if bullshit != "4" {bail!("Expected '4', found '{bullshit}'")}
        //         self.expect(RightParen)?;
        //         self.expect(Comma)?;
        //         let rd = self.parse_reg()?;
        //         Instruction::LdIdx{ rs, ri, rd }
        //     },
        //     _ => bail!("Invalid load operand '{}'", token.get_str(self.source))
        // })
    }

    fn parse_store(&mut self) -> Result<Instruction> {
        let rs = self.parse_reg()?;
        self.expect(Comma)?;
        let token = self.peek()?;
        Ok(match token.kind {
            Immediate => {
                let off = self.parse_imm()?.scale(4)?.try_into_imm4(true)?;
                self.expect(LeftParen)?;
                let rd = self.parse_reg()?;
                self.expect(RightParen)?;
                Instruction::StOff { rs, off, rd }
            },
            LeftParen => {
                self.advance()?;
                let rd = self.parse_reg()?;
                self.expect(Comma)?;
                let ri = self.parse_reg()?;
                self.expect(Comma)?;
                let bullshit = self.expect(Immediate)?.get_str(self.source);
                if bullshit != "4" {bail!("Expected '4', found '{bullshit}'")}
                self.expect(RightParen)?;
                Instruction::StIdx { rs, rd, ri }
            },
            _ => bail!("Invalid store operand '{}'", token.get_str(self.source))
        })
    }

    fn parse_binary(&mut self, kind: TokenType) -> Result<Instruction> {
        let rs = self.parse_reg()?;
        self.expect(Comma)?;
        let rd = self.parse_reg()?;
        Ok(match kind {
            Mov => { Instruction::Mov { rs, rd } },
            And => { Instruction::And { rs, rd } },
            Add => { Instruction::Add { rs, rd } },
            _ => unreachable!()
        })
    }

    fn parse_unary(&mut self, kind: TokenType) -> Result<Instruction> {
        let rd = self.parse_reg()?;
        Ok(match kind {
            Inc => { Instruction::Inc { rd } },
            Inca => { Instruction::Inca { rd } },
            Dec => { Instruction::Dec { rd } },
            Deca => { Instruction::Deca { rd } },
            Not => { Instruction::Not { rd } },
            _ => unreachable!()
        })
    }

    fn parse_shift(&mut self, kind: TokenType) -> Result<Instruction> {
        self.expect(Dollar)?;
        let imm = self.parse_imm()?.try_into_imm8(false)? as i8;
        let off: u8 = match kind {
            Shl => { imm as u8 },
            Shr => { -imm as u8 },
            _ => unreachable!()
        };
        self.expect(Comma)?;
        let rd = self.parse_reg()?;
        Ok(Instruction::Shft { rd, off })
    }

    fn parse_branch(&mut self) -> Result<Instruction> {
        let a = self.parse_label()?;
        Ok(Instruction::Br { a })
    }

    fn parse_conditional(&mut self, kind: TokenType) -> Result<Instruction> {
        let rr = self.parse_reg()?;
        self.expect(Comma)?;
        let a = self.parse_label()?;
        Ok(match kind {
            Beq => Instruction::Beq { rr, a },
            Bgt => Instruction::Bgt { rr, a },
            _ => unreachable!()
        })
    }

    fn parse_jump(&mut self) -> Result<Instruction> {
        let token = self.peek()?;
        Ok(match token.kind {
            Label => {
                let a = self.parse_label()?;
                Instruction::JLab { a }
            },
            Immediate => {
                match self.peek_two()?.kind {
                    LeftParen => {
                        let off = self.parse_imm()?.scale(2)?.try_into_imm8(true)?;
                        self.advance()?;
                        let rd = self.parse_reg()?;
                        self.expect(RightParen)?;
                        Instruction::JInd { rd, off }
                    }
                    _ => {
                        let a = self.parse_imm()?.try_into_imm32(false)?;
                        Instruction::JAdd { a }
                    }
                }
            },
            Asterisk => {
                self.advance()?;
                let token = self.peek()?;
                match token.kind {
                    Immediate => {
                        let off = self.parse_imm()?.scale(4)?.try_into_imm8(true)?;
                        self.expect(LeftParen)?;
                        let rd = self.parse_reg()?;
                        self.expect(RightParen)?;
                        Instruction::JDInd { rd, off }
                    },
                    LeftParen => {
                        self.advance()?;
                        let rd = self.parse_reg()?;
                        self.expect(Comma)?;
                        let ri = self.parse_reg()?;
                        self.expect(Comma)?;
                        let bullshit = self.expect(Immediate)?.get_str(self.source);
                        if bullshit != "4" {bail!("Expected '4', found '{bullshit}'")}
                        self.expect(RightParen)?;
                        Instruction::JDIdx { rd, ri }
                    },
                    _ => bail!("Invalid jump operand '{}'", token.get_str(self.source))
                }
            },
            _ => bail!("Invalid jump operand '{}'", token.get_str(self.source))
        })
    }

    fn parse_gpc(&mut self) -> Result<Instruction> {
        self.expect(Dollar)?;
        let off = self.parse_imm()?.scale(2)?.try_into_imm4(false)?;
        self.expect(Comma)?;
        let rd = self.parse_reg()?;
        Ok(Instruction::Gpc { off, rd })
    }

    fn parse_syscall(&mut self) -> Result<Instruction> {
        self.expect(Dollar)?;
        let call: u8 = self.parse_imm()?.try_into_imm8(false)?;
        Ok(Instruction::Sys { call })
    }

    pub fn parse(mut self) -> Result<isa::Program> {
        while !self.at_end() {
            let token = self.advance()?;
            let inst = match token.kind {
                Pos => { self.expect(Immediate)?; continue }, // TODO: handle .pos directives
                Long => { self.parse_long()? },
                Label => {
                    let label = token.get_str(self.source).to_string();
                    self.expect(Colon)?;
                    Instruction::Label(isa::Label{
                        label,
                        source: token.lexeme
                    })
                },
                Ld => { self.parse_load()? },
                St => { self.parse_store()? },
                Halt => { Instruction::Halt },
                Nop => { Instruction::Nop },
                Mov | Add | And => { self.parse_binary(token.kind)? },
                Inc | Inca | Dec | Deca | Not => { self.parse_unary(token.kind)? },
                Shl | Shr => { self.parse_shift(token.kind)? },
                Br => { self.parse_branch()? },
                Beq | Bgt => { self.parse_conditional(token.kind)? },
                J => { self.parse_jump()? },
                Gpc => { self.parse_gpc()? },
                Sys => { self.parse_syscall()? },
                _ => { bail!("Invalid token detected: expected instruction or assembler directive, found '{}'", token.get_str(self.source)) }
            };
            println!("{}", inst);
            self.instructions.push(inst);
        }

        Ok(isa::Program(self.instructions))
    }
}