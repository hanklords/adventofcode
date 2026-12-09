use crate::PasswordGenerator;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, newline, usize};
use nom::combinator::map;
use nom::sequence::{preceded, terminated};
use nom::{IResult, Parser};

pub fn parse_generator(input: &str) -> IResult<&str, PasswordGenerator> {
    map(
        (
            terminated(preceded(tag("Seed: "), map(alpha1, Vec::from)), newline),
            terminated(preceded(tag("Password start: "), usize), newline),
            terminated(preceded(tag("Password length: "), usize), newline),
        ),
        |(seed, start, length)| PasswordGenerator {
            seed,
            start,
            length,
        },
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() {}
}
