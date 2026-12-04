use clap::Parser;
use thiserror::Error;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::str::FromStr;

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
    MalformedInput
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    let input = read_input(args.input.as_deref())?;
    let instructions_count = input.iter().map(|barcode| barcode.shortest_sequence().0.len() );
    let total_instructions: usize = instructions_count.sum();
    println!("total instructions: {}", total_instructions);


    Ok(())
}


fn parse_input_split(input: impl BufRead) -> Result<Vec<BarCode>, ProgramError> {
    input
        .lines()
        .take_while(|line_io|
            line_io
                .as_ref()
                .is_ok_and(|line| !line.is_empty())
        )
        .map(|line| line?.parse())
        .collect()
}

fn parse_input_merged(input: impl BufRead) -> Result<Vec<BarCode>, ProgramError> {
    let lines: std::io::Result<Vec<_>> = input
        .lines()
        .take_while(|line_io|
            line_io
                .as_ref()
                .is_ok_and(|line| !line.is_empty())
        )
        .collect();

    Ok(vec![lines?.join("").parse()?])
}

fn parse_input(input: impl BufRead) -> Result<Vec<BarCode>, ProgramError> {
    parse_input_merged(input)
}

fn read_input(filename: Option<&Path>) -> Result<Vec<BarCode>, ProgramError> {
    use std::io::{self, BufReader};
    use std::fs::File;


    let input = match filename {
        Some(path) => 
            parse_input(
                BufReader::new(File::open(path)?)
        ),
        None => 
            parse_input(
                io::stdin().lock()
            ),
    }?;

    Ok(input)
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Code {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown
}

impl TryFrom<u8> for Code {
    type Error = ProgramError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(
            match value {
                b'r' => Self::Red,
                b'o' => Self::Orange,
                b'y' => Self::Yellow,
                b'g' => Self::Green,
                b'b' => Self::Blue,
                b'v' => Self::Violet,
                b'?' => Self::Unknown,
                _ => return Err(ProgramError::MalformedInput)
            }
        )
    }
}



#[derive(Debug, PartialEq, Eq, Clone)]
struct BarCode(Vec<Code>);

impl BarCode {
    fn shortest_sequence(&self) -> BarCodeSequence {
        dbg!(self);
        for len in 1..self.0.len() {
            let mut sequence = BarCodeSequence(
                self.0[0..len].to_vec()
            );

            let mut found = true;
            for chunk in self.0.chunks(len) {
                if !sequence.match_sequence_iter(BarCodeSequence(chunk.to_vec())) {
                    found = false;
                    break;
                }
            }

            if found {
                return sequence;
            }
        }

        BarCodeSequence(self.0.clone())
    }

}

#[derive(Debug, PartialEq, Eq, Clone)]
struct BarCodeSequence(Vec<Code>);

impl BarCodeSequence {
    fn match_sequence_iter(&mut self, sequence: BarCodeSequence) -> bool {
        for idx in 0..sequence.0.len() {
            if self.0[idx] == Code::Unknown {
                self.0[idx] = sequence.0[idx];
            } else if sequence.0[idx] == Code::Unknown {
                continue;
            } else if self.0[idx] == sequence.0[idx] {
                continue;
            } else {
                return false;
            }
        }

        true
    }
    
}


impl FromStr for BarCode {
    type Err = ProgramError;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(
            BarCode(s
                .bytes()
                .map(|b| Code::try_from(b))
                .collect::<Result<Vec<_>, _>>()?
            )
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() -> Result<(), ProgramError>{
        use Code::*;

        assert_eq!("rgb?".parse::<BarCode>()?, BarCode(vec![Red, Green, Blue, Unknown]));
        Ok(())
    }

}

