use clap::Parser;
use clap::error::Result;
use thiserror::Error;
use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};

mod parser;

use parser::Connection;

pub type Id = u32;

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

    let grid = Grid::new(input);
    let diag = grid.diag();
    println!("center ID: {}", diag[diag.len()/2 ]);

    let mut coords = grid.build_grid();

    let dim = coords.len().isqrt() as u32;
    let (need_mirror, rotation) = orientation(&coords);
    for coord in coords.values_mut() {
        *coord = coord
                    .mirror(need_mirror)
                    .rotate(dim, rotation);
    }

    let (x_shift, y_shift) = coord_shift(&coords);
    for coord in coords.values_mut() {
        *coord = coord.shift(x_shift, y_shift);
    }

    let coords_result = coords[&2026];
    println!("ID 2026: {},{}", coords_result.x, coords_result.y);

    Ok(())
}

fn parse_input(input: impl BufRead) -> Result<Vec<Connection>, ProgramError> {
    input
        .lines()
        .take_while(|line_io| line_io
                                .as_ref()
                                .is_ok_and(|line| !line.is_empty())
        )
        .map(|line| {
            let line = line?;
            parser::connection(&line)
                .map(|(_, connection)| connection)
                .map_err(|_| ProgramError::MalformedInput)
        })
        .collect::<Result<Vec<_>, ProgramError>>()
}

fn read_input(filename: Option<&Path>) -> Result<Vec<Connection>, ProgramError> {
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

#[derive(Debug)]
struct Grid {
    connections: HashMap<Id, Vec<Id>>,
}

impl Grid {
    fn new(input: Vec<Connection>) -> Grid{
        let mut connections: HashMap<Id, Vec<Id>> = HashMap::new();

        for c in input {
            let id = c.light_id;
            let links = c.connections;

            connections
                .entry(id)
                .or_default()
                .extend(links.iter().copied());

            for link in links {
                connections.entry(link).or_default().push(id);
            }
        }

        Grid{connections}
    }
    
    fn is_corner(&self, id: Id) -> bool {
        self.connections[&id].len() == 2
    }

    fn is_edge(&self, id: Id) -> bool {
        self.connections[&id].len() == 3
    }

    fn fist_corner(&self) -> Id {
        *self.connections
            .keys()
            .find(|k| self.is_corner(**k))
            .expect("missing corner")
    }

    fn square_point(&self, partial_square: &PartialSquare) -> Option<PartialSquare> {
        if partial_square.edges.is_empty() {
            return None;
        }

        let edge1_connections = self.connections[&partial_square.edges[0]].clone();
        let edge2_connections = self.connections[&partial_square.edges[1]].clone();

        for diag in edge1_connections {
            if diag != partial_square.diag && edge2_connections.contains(&diag) {
                let mut edges = vec![];
                for point_connection in &self.connections[&diag] {
                    if !partial_square.edges.contains(&point_connection) {
                        edges.push(*point_connection);
                    }
                }
                return Some(PartialSquare {diag, edges});
            }
        }

        panic!("diagonal point not found {}, {}", partial_square.edges[0], partial_square.edges[1]);
    }

    fn diag(&self) -> Vec<Id> {
        let diag_len = self.connections.len().isqrt();
        let first_corner = self.fist_corner();

        let first_diag = PartialSquare {
            diag: first_corner,
            edges: self.connections[&first_corner].clone(),
        };
        std::iter::successors(Some(first_diag), |partial_square| self.square_point(partial_square))
            .take(diag_len)
            .map(|partial_square| partial_square.diag)
            .collect()
    }

    fn first_edge(&self, x: bool) -> Vec<Id> {
        let corner = self.fist_corner();
        let first_neighbor = self.connections[&corner][
            if x {0} else {1}
        ];
        std::iter::successors(Some((corner, first_neighbor)), |(prev_id, id)| {
            if self.is_corner(*id) {
                return None;
            } 

            for neigh in &self.connections[&id] {
                if neigh != prev_id && (self.is_edge(*neigh) || self.is_corner(*neigh)) {
                    return Some((*id, *neigh));
                }
            }

            None
        })
        .map(|(_prev_id, id)| id)
        .collect()
    }

    fn build_grid(&self) -> HashMap<Id, Coord> {
        let mut coord = HashMap::new();

        // diagonal
        let diag = self.diag();
        for (pos, id) in diag.iter().enumerate() {
            coord.insert(*id, Coord {x: pos as u32, y: pos as u32});
        }

        // Right-high half
        let mut line = self.first_edge(true);
        for (x, id) in line.iter().enumerate() {
            coord.insert(*id, Coord {x: x as u32 + 1, y: 0});
        }

        for y in 1.. {
            let next_line: Vec<Id> = line
                .iter()
                .flat_map(|id|
                    self.connections[id]
                        .iter()
                        .filter(|neigh| !coord.contains_key(*neigh))
                )
                .copied()
                .collect();

            for (x, id) in next_line.iter().copied().enumerate() {
                coord.insert(id, Coord {x: (x + y + 1) as u32, y: y as u32});
            }

            if line.len() == 1 {
                break;
            }
            line = next_line;
        }


        // Left low half
        let mut line = self.first_edge(false);
        for (y, id) in line.iter().enumerate() {
            coord.insert(*id, Coord {x: 0, y: y as u32 + 1});
        }

        for x in 1.. {
            let next_line: Vec<Id> = line
                .iter()
                .flat_map(|id|
                    self.connections[id]
                        .iter()
                        .filter(|neigh| !coord.contains_key(*neigh))
                )
                .copied()
                .collect();

            for (y, id) in next_line.iter().copied().enumerate() {
                coord.insert(id, Coord {x: x as u32, y: (x + y +1) as u32});
            }

            if line.len() == 1 {
                break;
            }
            line = next_line;
        }

        coord
    }

}

#[derive(Debug)]
struct PartialSquare {
    diag: Id,
    edges: Vec<Id>,
}


#[derive(Debug, Clone, Copy)]
struct Coord {
    x: u32,
    y: u32,
}

impl Coord {
    fn rotate(self, dim: u32, rotation: Rotation) -> Coord {
        match rotation {
            Rotation::Rotation0 => self,
            Rotation::Rotation90 => self.rotate_90(dim),
            Rotation::Rotation180 => self
                                        .rotate_90(dim)
                                        .rotate_90(dim),
            Rotation::Rotation270 => self
                                        .rotate_90(dim)
                                        .rotate_90(dim)
                                        .rotate_90(dim),
        }
    }

    fn rotate_90(self, dim: u32) -> Coord {
        Coord {
            x: dim - self.y,
            y: self.x,
        }
    }

    fn mirror(self, mirror: bool) -> Coord {
        if mirror {
            Coord {
                x: self.y,
                y: self.x,
            }
        } else {
            self
        }
    }

    fn shift(self, x: u32, y: u32) -> Coord {
        Coord {
            x: self.x + x,
            y: self.y + y,
        }
    }
}


#[derive(Debug, Clone, Copy)]
struct Vector {
    x: i32,
    y: i32,
}

impl std::ops::Sub for Coord {
    type Output = Vector;
    fn sub(self, other: Self) -> Self::Output {
        Vector {
            x: self.x as i32 - other.x as i32,
            y: self.y as i32 - other.y as i32,
        }
    }
}

impl Vector {
    fn cross(self, other: Vector) -> i32 {
        self.x * other.y - self.y * other.x
    }

    fn dot(self, other: Vector) -> i32 {
        self.x * other.x + self.y * other.y
    }

    fn rotate_90(self) -> Vector {
        Vector {
            x: -self.y,
            y: self.x,
        }
    }

    fn mirror(self) -> Vector {
        Vector {
            x: self.y,
            y: self.x,
        }
    }
}

#[allow(unused)]
fn print_coords(coords: &HashMap<Id, Coord>) {
    let size = coords.len().isqrt() as u32;
    for y in 0..size {
        let mut line0 = coords.iter().filter(|(_,v)| v.y == y).collect::<Vec<_>>();
        line0.sort_unstable_by_key(|(_,v)| v.x);
        for p in &line0 {
            print!("{:04} ", *p.0);
        }
        println!();
    }
}

#[derive(Debug, Copy, Clone)]
enum Rotation {
    Rotation0,
    Rotation90,
    Rotation180,
    Rotation270,
}

fn orientation(coords: &HashMap<Id, Coord>) -> (bool, Rotation){
    let ref_id1 = Coord {x: 47, y: 30};
    let ref_id2 = Coord {x: 29, y: 59};
    let ref_id3 = Coord {x: 56, y: 35};

    let u_ref = ref_id2 - ref_id1;
    let v_ref = ref_id3 - ref_id1;
    let cross_ref = u_ref.cross(v_ref);

    let u = coords[&2] - coords[&1];
    let v = coords[&3] - coords[&1];
    let cross = u.cross(v);

    let need_mirror = cross_ref.is_positive() != cross.is_positive();
    let final_rotation = |u: Vector| {
        // We want cross = 0 and dot > 0
        if u.cross(u_ref) == 0 {
            if u.dot(u_ref) > 0 {
                Rotation::Rotation0
            } else {
                Rotation::Rotation180
            }
        } else {
            if u.rotate_90().dot(u_ref) > 0 {
                Rotation::Rotation90
            } else {
                Rotation::Rotation270
            }
        }
    };

    if need_mirror {
        (true, final_rotation(u.mirror()))
    } else {
        (false, final_rotation(u))
    }
}

fn coord_shift(coords: &HashMap<Id, Coord>) -> (u32, u32) {
    let ref_id1 = Coord {x: 47, y: 30};

    (
        ref_id1.x - coords[&1].x,
        ref_id1.y - coords[&1].y,
    )
}

