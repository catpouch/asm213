use std::{collections::{HashMap, BTreeMap}, range::Range};
use anyhow::{Result, bail};

use crate::bail_at;

pub type Lexeme = Range<usize>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Pos,
    Long,
    Immediate,
    Label,
    Register,
    LeftParen,
    RightParen,
    Comma,
    Asterisk,
    Dollar,
    Colon,
    Ld,
    St,
    Halt,
    Nop,
    Mov,
    Add,
    And,
    Inc,
    Inca,
    Dec,
    Deca,
    Not,
    Shl,
    Shr,
    Br,
    Beq,
    Bgt,
    J,
    Gpc,
    Sys
}

#[derive(Clone, Copy)]
pub struct Token {
    pub kind: TokenType,
    pub lexeme: Lexeme
}

impl Token {
    pub fn get_str<'a>(&self, source: &'a str) -> &'a str {
        &source[self.lexeme]
    }
}

pub struct Lexer<'a> {
    source: &'a [u8],
    start: usize,
    current: usize,
    tokens: Vec<Token>,
    line_map: BTreeMap<usize, u32>,
    keywords: HashMap<&'static str, TokenType>
}

pub struct LexerOutput {
    pub tokens: Vec<Token>,
    pub line_map: BTreeMap<usize, u32>,
}

fn whitespace(char: u8) -> bool {
    matches!(char, b'\t'..=b'\r' | b' ')
}

fn num(char: u8) -> bool {
    matches!(char, b'0'..=b'9')
}

fn hex(char: u8) -> bool {
    matches!(char, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')
}

fn word(char: u8) -> bool {
    matches!(char, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Result<Self> {
        if !source.is_ascii() {
            bail!("Input string contains non-ASCII characters!");
        }
        use TokenType::*;
        let keywords = HashMap::from([
            ("ld", Ld),
            ("st", St),
            ("halt", Halt),
            ("nop", Nop),
            ("mov", Mov),
            ("add", Add),
            ("and", And),
            ("inc", Inc),
            ("inca", Inca),
            ("dec", Dec),
            ("deca", Deca),
            ("not", Not),
            ("shl", Shl),
            ("shr", Shr),
            ("br", Br),
            ("beq", Beq),
            ("bgt", Bgt),
            ("j", J),
            ("gpc", Gpc),
            ("sys", Sys)
        ]);
        Ok(Self {
            source: source.as_bytes(),
            start: 0,
            current: 0,
            tokens: Vec::new(),
            line_map: BTreeMap::new(),
            keywords
        })
    }

    fn advance(&mut self) -> Result<u8> {
        if self.at_end() {
            bail_at!(self.get_current_span(), "EOF reached!");
        }
        let char = self.source[self.current];
        self.current += 1;
        Ok(char)
    }

    fn peek(&self) -> u8 {
        self.source[self.current]
    }

    fn expect(&mut self, str: &str) -> Result<()> {
        let found = str::from_utf8(&self.source[self.current..self.current+str.len()]).unwrap(); // source is guaranteed UTF-8
        if found != str {
            bail_at!(self.get_current_span(), "Expected {}, found {}", str, found);
        }
        self.current += str.len();
        Ok(())
    }

    fn at_end(&self) -> bool {
        self.current == self.source.len()
    }

    // unwrap is guaranteed safe: self.source comes from a string and is never mutated
    fn get_current_token(&self) -> &str {
        str::from_utf8(&self.source[self.start..self.current]).unwrap()
    }

    fn get_current_span(&self) -> Lexeme {
        (self.start..self.current).into()
    }

    fn add_token(&mut self, kind: TokenType) {
        self.tokens.push(Token {
            kind,
            lexeme: (self.start..self.current).into()
        });
    }

    fn scan_token(&mut self) -> Result<()> {
        use TokenType::*;

        self.start = self.current;
        let char = self.advance()?;
        if char == b'#' {
            while !self.at_end() && self.peek() != b'\n' {
                self.advance()?;
            }
            return Ok(())
        }
        let kind = match char {
            b'(' => LeftParen,
            b')' => RightParen,
            b',' => Comma,
            b'*' => Asterisk,
            b'$' => Dollar,
            b':' => Colon,
            b'.' => {
                if let Ok(()) = self.expect("pos") {Pos}
                else if let Ok(()) = self.expect("long") {Long}
                else {bail_at!(self.get_current_span(), "Expected .pos or .long")}
            },
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                if char == b'r' && num(self.peek()) {
                    while !self.at_end() && num(self.peek()) {
                        self.advance()?;
                    }
                    Register
                } else {
                    while word(self.peek()) {
                        self.advance()?;
                    }
                    if let Some(kw) = self.keywords.get(self.get_current_token()) {
                        *kw
                    } else {
                        Label
                    }
                }
            },
            b'0'..=b'9' | b'-' => {
                if char == b'0' && self.peek() == b'x' {
                    self.advance()?;
                    while !self.at_end() && hex(self.peek()) {
                        self.advance()?;
                    }
                } else {
                    while !self.at_end() && num(self.peek()) {
                        self.advance()?;
                    }
                }
                Immediate
            },
            _ => bail_at!(self.get_current_span(), "Unexpected character '{}'", char as char)
        };

        self.add_token(kind);
        Ok(())
    }

    pub fn lex(mut self) -> Result<LexerOutput> {
        let mut line = 1;
        self.line_map.insert(0, 1);
        while !self.at_end() {
            if self.peek() == b'\n' {
                line += 1;
                self.line_map.insert(self.current + 1, line);
            }
            if whitespace(self.peek()) {
                self.current += 1;
            } else {
                self.scan_token()?;
            }
        }
        Ok(LexerOutput {
            tokens: self.tokens,
            line_map: self.line_map
        })
    }
}