use clap::Parser;
use clap::error::Result;
use thiserror::Error;
use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};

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
    MalformedInput
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    let input = read_input(args.input.as_deref())?;
    let instructions = Instructions(HashMap::from_iter(input));
    let solved = instructions.solve();

    let shovel = solved["SHOVEL"];
    println!("SHOVEL: {},{}", shovel.x, shovel.y);

    Ok(())
}

fn parse_input(input: impl BufRead) -> Result<Vec<(String, Location)>, ProgramError> {
    input
        .lines()
        .take_while(|line_io| line_io
                                .as_ref()
                                .is_ok_and(|line| !line.is_empty())
        )
        .map(|line| {
            let line = line?;
            parser::parse_instruction(&line)
                .map(|(_, connection)| connection)
                .map_err(|_| ProgramError::MalformedInput)
        })
        .collect::<Result<Vec<_>, ProgramError>>()
}

fn read_input(filename: Option<&Path>) -> Result<Vec<(String, Location)>, ProgramError> {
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


#[derive(Debug, Clone, Copy)]
struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    fn move_by(self, other: Coord) -> Coord {
        Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn between(self, other: Coord) -> Coord {
        Coord {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }

    fn negate(self) -> Coord {
        Coord {
            x: -self.x,
            y: -self.y
        }
    }
}

#[derive(Debug, Clone)]
enum Location {
    At(Coord),
    From(Coord, String),
    Between(String, String),
}

#[derive(Debug, Clone)]
struct Instructions(HashMap<String, Location>);

impl Instructions {
    fn solve(self) -> HashMap<String, Coord> {
        let mut solved = HashMap::new();
        let mut found = true;

        while found {
            found = false;

            for (name, instruction) in &self.0 {
                let solved_new = match instruction {
                    Location::At(coord) => solved.insert(name.clone(), *coord).is_none(),
                    Location::From(coord, origin) => 
                        if let Some(found_coord) = Instructions::solve_from(&solved, *coord, origin) {
                            solved.insert(name.clone(), found_coord).is_none()
                        } else {
                            false
                        }
                    ,
                    Location::Between(a, b) => 
                        if let Some(found_coord) = Instructions::solve_between(&solved, a, b) {
                            solved.insert(name.clone(), *&found_coord).is_none()
                        } else {
                            false
                        }
                    ,
                };

                if solved_new {
                    found = true;
                }
            }
        }

        solved
    }

    fn solve_from(solved: &HashMap<String, Coord>, coord: Coord, origin: &str) -> Option<Coord> {
        solved.get(origin)
              .map(|orig_coord| orig_coord.move_by(coord))
    }

    
    fn solve_between(solved: &HashMap<String, Coord>, a: &str, b: &str) -> Option<Coord> {
        let solved_a = solved.get(a);
        let solved_b = solved.get(b);

        match (solved_a, solved_b) {
            (Some(coord_a), Some(coord_b)) => Some(coord_a.between(*coord_b)),
            _ => None
        }
    }
}
