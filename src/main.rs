use std::fs;
use anyhow::{Result, bail};

use crate::{codegen::Codegen, lexer::Lexer, parser::Parser};

mod lexer;
mod parser;
mod isa;
mod codegen;

const MAX_REGS: u8 = 8; // cannot exceed 16

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let output = match args.len() {
        0 => unreachable!(),
        1 => {
            println!("Usage: asm213 <INPUT_FILE> [OUTPUT_FILE]");
            return Ok(());
        },
        2 => { &args[1][..args[1].len()-2] },
        _ => { &args[2] }
    };

    if !args[1].ends_with(".s") {
        bail!("Input must have .s extension");
    }

    let source = fs::read_to_string(&args[1])?;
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
    println!();

    fs::write(output, bytes_out)?;

    Ok(())
}
