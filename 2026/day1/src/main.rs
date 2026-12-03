use clap::Parser;
use thiserror::Error;
use std::io::BufRead;
use std::path::{Path, PathBuf};

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    input: Option<PathBuf>,

}

#[derive(Error, Debug)]
pub enum ProgramError {
    #[error("input error")]
    Input(#[from] std::io::Error),

    #[error("parse error")]
    NumParseError(#[from] std::num::ParseIntError),
}

fn main() -> Result<(), ProgramError> {
    let args = Args::parse();
    read_input(args.input.as_deref())?;

    Ok(())
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Id(u32);

fn parse_input(input: impl BufRead) -> Result<Vec<Id>, ProgramError> {
    input
        .lines()
        .map(|line| Ok(Id(line?.parse()?)))
        .collect()
}

fn read_input(filename: Option<&Path>) -> Result<(), ProgramError> {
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

    let ids = order_ids(input);
    let most = compute_most(&ids);
    let least = compute_least(&ids);
    println!("most {}", most);
    println!("least {}", least);

    Ok(())
}

fn order_ids(id_list: Vec<Id>) -> Vec<Id> {
    let mut ids = std::collections::HashMap::<Id, usize>::new();

    for id in id_list{
        *ids.entry(id).or_default() += 1;
    }

    let mut list: Vec<_> = ids.into_iter().collect();
    list.sort_by_key(|(_k,v)| *v);
    list.into_iter()
        .map(|(k,_v)| k)
        .collect()
}

fn compute_most(ids: &Vec<Id>) -> u32 {
    ids
        .iter()
        .rev()
        .take(3)
        .map(|id| id.0) 
        .product()
}

fn compute_least(ids: &Vec<Id>) -> u32 {
    ids
        .iter()
        .take(3)
        .map(|id| id.0) 
        .product()
}
