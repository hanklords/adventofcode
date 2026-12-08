use crate::{Location, Coord};
use nom::branch::alt;
use nom::combinator::{map};
use nom::{IResult, Parser};
use nom::sequence::{preceded, separated_pair};
use nom::character::complete::{i32, alpha1, space1};
use nom::bytes::complete::tag;



fn signed_number(input: &str) -> IResult<&str, i32> {
    i32.parse(input)
}

fn name(input: &str) -> IResult<&str, String> {
    map(alpha1, String::from)
        .parse(input)
}

fn coordinate(input: &str) -> IResult<&str, Coord> {
    let (input, (x,y)) = separated_pair(signed_number, tag(","), signed_number).parse(input)?;

    Ok((input,
        Coord{x,y}
    ))
}

fn at(input: &str) -> IResult<&str, Location> {
     map(
        preceded(tag("is at "), coordinate),
        Location::At
    ).parse(input)
}

fn from(input: &str) -> IResult<&str, Location> {
    let (input,
    (_, coordinate, _, name)) = (tag("is "), coordinate, tag(" from "), name).parse(input)?;

    Ok((input,
        Location::From(coordinate, name)
    ))
}

fn between(input: &str) -> IResult<&str, Location> {
     map(
        preceded(
            tag("is between "),
            separated_pair(name, tag(" and "), name)), |(name1, name2)|
        Location::Between(name1, name2)
    ).parse(input)
}

pub fn parse_instruction(input: &str) -> IResult<&str, (String, Location)> {
    separated_pair(name, space1, alt((at, from, between))).parse(input)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() {
    }
}

