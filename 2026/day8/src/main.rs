use clap::Parser;
use clap::error::Result;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use thiserror::Error;

mod parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    input: Option<PathBuf>,
}

#[derive(Error, Debug)]
enum ProgramError {
    #[error("input error")]
    Input(#[from] std::io::Error),

    #[error("parse error")]
    NumParseError(#[from] std::num::ParseIntError),

    #[error("malformed input")]
    MalformedInput,
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    let part1 = read_input(args.input.as_deref())?;
    let part2 = PasswordGenerator {
        seed: part1.seed.clone(),
        start: part1.start + 100000000000000,
        length: part1.length,
    };

    println!("part 1: {}", part1.generate());
    println!("part 2: {}", part2.generate());
    Ok(())
}

fn parse_input(mut input: impl BufRead) -> Result<PasswordGenerator, ProgramError> {
    let mut buf = String::new();
    loop {
        let mut line = String::new();
        input.read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
        buf.push_str(&line);
    }

    parser::parse_generator(&buf)
        .map(|(_, value)| value)
        .map_err(|_| ProgramError::MalformedInput)
}

fn read_input(filename: Option<&Path>) -> Result<PasswordGenerator, ProgramError> {
    use std::fs::File;
    use std::io::{self, BufReader};

    let input = match filename {
        Some(path) => parse_input(BufReader::new(File::open(path)?)),
        None => parse_input(io::stdin().lock()),
    }?;

    Ok(input)
}

#[derive(Clone)]
struct PasswordGenerator {
    seed: Vec<u8>,
    start: usize,
    length: usize,
}

impl std::fmt::Debug for PasswordGenerator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let seed = String::from_utf8_lossy(&self.seed);
        f.debug_struct("PasswordGenerator")
            .field("seed", &seed)
            .field("start", &self.start)
            .field("length", &self.length)
            .finish()
    }
}

impl PasswordGenerator {
    pub fn generate(&self) -> String {
        let mut password = String::with_capacity(self.length);
        for index in self.start - 1..self.end() - 1 {
            password.push(self.char_at(index) as char);
        }
        password
    }

    fn end(&self) -> usize {
        self.start + self.length
    }

    fn char_at(&self, mut index: usize) -> u8 {
        while index >= self.seed.len() {
            let step = self.step_for_index(index);
            let previous_length = self.step_length(step - 1);
            let offset = index - previous_length;
            index = 2 * step - 2 - offset;
        }
        self.seed[index]
    }

    fn step_for_index(&self, index: usize) -> usize {
        let additional = index - self.seed.len() + 1;
        let mut low = 1;
        let mut high = 1;
        while triangular(high) < additional {
            high *= 2;
        }
        while low < high {
            let middle = low + (high - low) / 2;
            if triangular(middle) >= additional {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        low
    }

    fn step_length(&self, step: usize) -> usize {
        self.seed.len() + triangular(step)
    }

    fn step_count(&self) -> usize {
        if self.end() - 1 <= self.seed.len() {
            0
        } else {
            self.step_for_index(self.end() - 2)
        }
    }
}

fn triangular(value: usize) -> usize {
    value * (value + 1) / 2
}
