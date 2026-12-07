use std::{fs::{self, File}, io::{self, BufWriter, Write}, path::{Path, PathBuf}};
use anyhow::Result;
use clap::Parser as CliParser;

use crate::{codegen::Codegen, lexer::Lexer, parser::Parser};

mod lexer;
mod parser;
mod isa;
mod codegen;

const MAX_REGS: u8 = 8; // cannot exceed 16

#[derive(CliParser)]
#[command(version, about, long_about = None)]
struct Cli {
    input: PathBuf,
    #[arg(short, long)]
    output: Option<PathBuf>,
    #[arg(long)]
    symbols: bool
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let source = if cli.input == Path::new("-") {
        io::read_to_string(io::stdin())?
    } else {
        fs::read_to_string(&cli.input)?
    };

    let mut dest: Box<dyn Write> = match cli.output {
        Some(p) if p == Path::new("-") => {
            Box::new(BufWriter::new(io::stdout().lock()))
        },
        Some(p) => {
            Box::new(BufWriter::new(File::create(p)?))
        }
        None => {
            Box::new(BufWriter::new(File::create(cli.input.with_extension("bin"))?))
        }
    };

    let lexer = Lexer::new(&source)?;
    let lexer::LexerOutput { tokens, line_map } = lexer.lex()?;

    // for token in &tokens {
    //     println!("{:?}: {}", token.kind, token.get_str(&source));
    // }

    let parser = Parser::new(&source, tokens)?;
    let program = parser.parse()?;

    // println!("{}", program);

    let generator = Codegen::new(program);
    let codegen::CodegenOutput { bytes: bytes_out, label_table } = generator.generate()?;

    if cli.symbols {
        for (label, addr) in label_table {
            println!("0x{:08x} {label}", addr);
        }
    }

    dest.write(&bytes_out)?;

    Ok(())
}
