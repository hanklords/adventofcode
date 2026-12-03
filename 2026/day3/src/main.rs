use clap::Parser;
use clap::error::Result;
use thiserror::Error;
use std::io::BufRead;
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

    #[error("malformed input")]
    MalformedInput
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    let input = read_input(args.input.as_deref())?;

    let count = input.count_square();
    let rotated_count = input.count_rotated_square();
    println!("square count: {}", count);
    println!("rotated square count: {}", rotated_count);

    Ok(())
}


fn parse_input(input: impl BufRead) -> Result<Map, ProgramError> {
    let map: Map = Map(input
        .lines()
        .take_while(|line_io| line_io
                                .as_ref()
                                .is_ok_and(|line| !line.is_empty())
        )
        .map(|line| Ok(line?
                        .into_bytes()
                        .into_iter()
                        .map(|c| c == b'#')
                        .collect()
            )
        )
        .collect::<Result<Vec<Vec<_>>, std::io::Error>>()?);

    let size = map.0.len();
    for line in &map.0 {
        if line.len() != size {
            return Err(ProgramError::MalformedInput);
        }
    }
    Ok(map)
}

fn read_input(filename: Option<&Path>) -> Result<Map, ProgramError> {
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

#[derive(Debug, Clone)]
struct Map(Vec<Vec<bool>>);

impl Map {
    fn len(&self) -> isize {
        self.0.len() as isize
    }

    fn is_tree(&self, x: isize, y: isize) -> bool {
        x >= 0 &&
        y >= 0 &&
        x < self.len() &&
        y < self.len() &&
        self.0[x as usize][y as usize]
    }

    fn is_square(&self, x: isize, y: isize, size: isize) -> bool {
        self.is_tree(x       , y       ) &&
        self.is_tree(x + size, y       ) &&
        self.is_tree(x       , y + size) &&
        self.is_tree(x + size, y       ) &&
        self.is_tree(x + size, y + size)
    }

    fn count_square(&self) -> usize {
        let mut count = 0;

        for x in 0..self.len() {
        for y in 0..self.len() {
        for size in 1..self.len() - x {
            if self.is_square(x, y, size) {
                count += 1;
            }
        }
        }
        }

        count
    }

    fn is_rotated_square(&self, x1: isize, y1: isize, x2: isize, y2: isize) -> bool {
        let dx = x2 - x1;
        let dy = y2 - y1;

        dx >= 0 &&
        dy >  0 &&
        self.is_tree(x1, y1) &&
        self.is_tree(x2, y2) &&
        self.is_tree(x2 - dy, y2 + dx) &&
        self.is_tree(x1 - dy, y1 + dx)
    }

    fn count_rotated_square(&self) -> usize {
        let mut count = 0;

        for x1 in 0..self.len() {
        for y1 in 0..self.len() {
            for x2 in 0..self.len() {
            for y2 in 0..self.len() {
                if self.is_rotated_square(x1, y1, x2, y2) {
                    count += 1;
                }
            }
            }
        }
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() -> Result<(), ProgramError>{
        let map = parse_input(&br"#...#
.....
.....
.....
#...#
"[..])?;

        assert_eq!(map.len(), 5);
        Ok(())
    }

    #[test]
    fn test_tree() -> Result<(), ProgramError>{
        let map = parse_input(&br##"foo #"# bar"##[..]);
        let map = parse_input(&br"#...#
.....
.....
.....
#...#
"[..])?;
        
        assert_eq!(map.is_tree(0, 0), true);
        assert_eq!(map.is_tree(1, 0), false);

        assert_eq!(map.is_square(0, 0, 4), true);
        assert_eq!(map.is_square(0, 0, 5), false);
        assert_eq!(map.is_square(1, 0, 4), false);
        assert_eq!(map.is_square(0, 1, 4), false);

        assert_eq!(map.count_square(), 1);
        Ok(())
    }

}

