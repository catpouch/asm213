use std::{collections::BTreeMap, fs::{self, File}, io::{self, BufWriter, Write}, path::{Path, PathBuf}};
use anyhow::{Result, anyhow};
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

#[derive(Debug)]
struct Error {
    pub source: lexer::Lexeme,
    pub message: String
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub trait At<T> {
    fn at(self, source: lexer::Lexeme) -> Result<T>;
}

impl<T, E: std::fmt::Display> At<T> for std::result::Result<T, E> {
    fn at(self, source: lexer::Lexeme) -> Result<T> {
        self.map_err(|e| Error { source, message: e.to_string() }.into())
    }
}

#[macro_export]
macro_rules! bail_at {
    ($source:expr, $($arg:tt)*) => {
        return Err(crate::Error { source: $source, message: format!($($arg)*) }.into())
    };
}

fn attach_context(e: anyhow::Error, line_map: &BTreeMap<usize, u32>) -> anyhow::Error {
    match e.chain().find_map(|e| e.downcast_ref::<Error>()) {
        Some(e) => {
            let (col_start, line) = line_map.range(..=e.source.start).next_back().expect("Something went very wrong.");
            let col = e.source.start - col_start + 1;
            anyhow!("error: {} ({line}:{col})", e.message)
        },
        None => {
            anyhow!("error: {:#}", e)
        }
    }
}

fn assemble(source: String) -> Result<codegen::CodegenOutput> {
    let lexer = Lexer::new(&source)?;
    let line_map = lexer.scan_lines();
    let tokens = lexer.lex().map_err(|e| attach_context(e, &line_map))?;


    let parser = Parser::new(&source, tokens)?;
    let program = parser.parse().map_err(|e| attach_context(e, &line_map))?;

    let generator = Codegen::new(program);
    generator.generate().map_err(|e| attach_context(e, &line_map))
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

    let codegen::CodegenOutput { bytes, label_table } = match assemble(source) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e:#}");
            std::process::exit(1);
        }
    };

    if cli.symbols {
        for (label, addr) in label_table {
            println!("0x{:08x} {label}", addr);
        }
    }
    dest.write(&bytes)?;

    Ok(())
}
