use std::{collections::{BTreeMap, HashMap}, fs::{self, File}, io::{self, BufWriter, Write}, path::{Path, PathBuf}};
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

struct AssemblerOutput {
    bytes: Vec<u8>,
    line_map: BTreeMap<usize, u32>,
    label_table: HashMap<isa::Label, u32>
}

fn assemble(source: String) -> Result<AssemblerOutput> {
    let lexer = Lexer::new(&source)?;
    let lexer::LexerOutput { tokens, line_map } = lexer.lex()?;

    let parser = Parser::new(&source, tokens)?;
    let program = parser.parse()?;

    let generator = Codegen::new(program);
    let codegen::CodegenOutput { bytes, label_table } = generator.generate()?;

    Ok(AssemblerOutput { bytes, line_map, label_table })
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

    // TODO: FINISH THIS
    match assemble(source) {
        Err(e) => {

        },
        Ok(AssemblerOutput { bytes, line_map, label_table }) => {
            if cli.symbols {
                for (label, addr) in label_table {
                    println!("0x{:08x} {label}", addr);
                }
            }
            dest.write(&bytes)?;
        }
    }

    Ok(())
}
