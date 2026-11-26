use std::fs;
use anyhow::Result;

use crate::{codegen::Codegen, lexer::Lexer, parser::Parser};

mod lexer;
mod parser;
mod isa;
mod codegen;

const MAX_REGS: u8 = 8; // cannot exceed 16

fn main() -> Result<()> {
    let source = fs::read_to_string("test.s")?;
    let lexer = Lexer::new(&source)?;
    let tokens = lexer.lex()?;

    for token in &tokens {
        println!("{:?}: {}", token.kind, token.get_str(&source));
    }

    let parser = Parser::new(&source, tokens)?;
    let program = parser.parse()?;

    println!("{}", program);

    let generator = Codegen::new(program);
    let bytes_out = generator.generate()?;

    for byte in &bytes_out {
        print!("{:02x}", byte);
    }

    Ok(())
}
