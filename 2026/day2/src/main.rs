use clap::Parser;
use clap::error::Result;
use thiserror::Error;
use std::io::BufRead;
use std::ops::Rem;
use std::path::{Path, PathBuf};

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

    #[error("parse error")]
    ProgramParseError(#[from] ProgramParseError),
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    let input = read_input(args.input.as_deref())?;
    let arranged = arrange_program(&input);

    println!("distance: {}", input.distance());
    println!("arranged distance: {}", arranged.distance());

    Ok(())
}


#[derive(Debug, PartialEq, Clone, Copy)]
enum Waypoint {
    Red, Orange, Yellow, Green, Blue, Violet
}

impl Waypoint {
    const REPEAT: usize = 6;

    fn from_u8(b: u8) -> Result<Self, ProgramParseError> {
        match b {
            b'r' => Ok(Waypoint::Red),
            b'o' => Ok(Waypoint::Orange),
            b'y' => Ok(Waypoint::Yellow),
            b'g' => Ok(Waypoint::Green),
            b'b' => Ok(Waypoint::Blue),
            b'v' => Ok(Waypoint::Violet),
            _ => Err(ProgramParseError)
        }
    }
    
    fn position(&self) -> usize {
        match self {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => 6,
        }
    }

    fn distance(&self, other: Waypoint) -> usize {
        (Self::REPEAT + self.position() - other.position() - 1) % Self::REPEAT + 1
    }

}

#[derive(Default, Debug, PartialEq, Clone)]
struct Program(Vec<Waypoint>);

impl Program {
    fn distance(&self) -> usize {
        self.0
            .iter()
            .fold((0, Waypoint::Red), |(acc, pos), w|
                (acc + w.distance(pos), *w)
            ).0
    }
}


#[derive(Error, Debug)]
#[error("program parse error")]
struct ProgramParseError;


fn parse_input(input: impl BufRead) -> Result<Program, ProgramError> {
    Ok(
        Program(
            input
                .bytes()
                .take_while(|b| b.as_ref().is_ok_and(|a| a.is_ascii_alphanumeric()))
                .map(|b| b.map_err(|_| ProgramParseError))
                .map(|b| Waypoint::from_u8(b?))
                .collect::<Result<Vec<_>, ProgramParseError>>()?
        )
    )
}

fn read_input(filename: Option<&Path>) -> Result<Program, ProgramError> {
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

fn count_waypoints(program: &Program, color: Waypoint) -> usize {
    program.0.iter().filter(|w| **w == color).count()
}

fn arrange_program(program: &Program) -> Program {
    let colors = [Waypoint::Red, Waypoint::Violet, Waypoint::Blue, Waypoint::Green, Waypoint::Yellow, Waypoint::Orange];
    let mut arranged = Program(vec![]);

    for color in colors {
        let mut seq = vec![color; count_waypoints(&program, color)];
        seq.fill(color);
        
        arranged.0.append(&mut seq);
    }

    arranged
}

#[cfg(test)]
mod tests {

use crate::*;

    #[test]
    fn test_parse() -> Result<(), ProgramError>{
        use Waypoint::*;

        let roygbv = parse_input(&b"roygbv"[..])?;

        assert_eq!(roygbv, Program(vec![Red, Orange, Yellow, Green, Blue, Violet]));
        Ok(())
    }

    #[test]
    fn test_waypoint_distance() {
        use Waypoint::*;

        assert_eq!(Waypoint::REPEAT, Red.distance(Red));
        assert_eq!(Waypoint::REPEAT, Violet.distance(Violet));
        assert_eq!(1, Orange.distance(Red));
        assert_eq!(3, Blue.distance(Orange));
        assert_eq!(5, Red.distance(Orange));
    }

    fn test_program_distance() {
        use Waypoint::*;

        assert_eq!(16, Program(vec![Orange, Blue, Blue, Violet, Blue]).distance());
    }
}

