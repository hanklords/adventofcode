use clap::Parser;
use thiserror::Error;
use std::io::BufRead;
use std::path::{Path, PathBuf};

mod parser;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Key {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl Key {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Self::Append(k) => value*10 + k,
            Self::Multiply(k) => value * k,
            Self::Divide(k) => value / k,
            Self::Replace(a, b) => u64::from_str_radix(
                                        &value.to_string()
                                             .replace(&a.to_string(), &b.to_string()),
                                        10
                                    ).unwrap(),
            Self::Oct =>
                u64::from_str_radix(&format!("{:o}", value), 10)
                    .unwrap(),
            Self::Bksp => value/10,
        }
    }
}

fn apply_sequence(sequence: &[Key]) -> u64 {
    sequence.iter().fold(0, |acc, k| {
        let compute = k.apply(acc);
        if compute > 9999 {
            acc
        } else {
            compute
        }
    })
}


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

    let mut numbers3 = std::collections::HashSet::new();
    for i in 0..input.len() {
    for j in 0..input.len() {
    for k in 0..input.len() {
        let sequencek = [input[i], input[j], input[k]];
        let number = apply_sequence(&sequencek);
        numbers3.insert(number);
    }
    }
    }
    let sum3 = numbers3.iter().sum::<u64>();
    println!("sum (3) is {}", sum3);


    let mut numbers4 = std::collections::HashSet::new();
    numbers4.insert(0);
    let mut found = true;
    while found {
        found = false;
        let mut new_values = vec![];
        for init in &numbers4 {
            for key in &input {
                let value = key.apply(*init);
                if value <= 9999 {
                    new_values.push(value);
                }
            }
        }

        for value in new_values {
            if numbers4.insert(value) {
                found = true;
            }
        }

    }

    let sum4 = numbers4.iter().sum::<u64>();
    println!("sum (4) is {}", sum4);
    Ok(())
}


fn parse_input(mut input: impl BufRead) -> Result<Vec<Key>, ProgramError> {
    let mut buf = String::new();

    let _ = input.read_line(&mut buf)?;

    match parser::keys(&buf) {
        Ok((rest, keys)) if rest.trim().is_empty() => Ok(keys),
        Ok(_) | Err(_) => Err(ProgramError::MalformedInput),
    }
}

fn read_input(filename: Option<&Path>) -> Result<Vec<Key>, ProgramError> {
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


#[cfg(test)]
mod tests {
    use crate::*;
    use std::io::Cursor;

    #[test]
    fn test_parse() -> Result<(), ProgramError> {
        let parsed = parse_input(Cursor::new("[1][*2][3]\n"))?;

        assert_eq!(
            parsed,
            vec![Key::Append(1), Key::Multiply(2), Key::Append(3)]
        );

        Ok(())
    }

    #[test]
    fn test_parse_malformed() {
        assert!(matches!(
            parse_input(Cursor::new("[1][2")),
            Err(ProgramError::MalformedInput)
        ));
    }
}

