use crate::Id;
use nom::combinator::map_res;
use nom::{IResult, Parser};
use nom::sequence::separated_pair;
use nom::character::complete::digit1;
use nom::multi::separated_list1;
use nom::bytes::complete::tag;

#[derive(Debug, Clone)]
pub struct Connection {
    pub light_id: Id,
    pub connections: Vec<Id>,
}

fn parse_id(input: &str) -> IResult<&str, Id> {
    map_res(
        digit1,
        |s: &str| s.parse()
    ).parse(input)
}

pub fn connection(input: &str) -> IResult<&str, Connection> {
    let (
        input,
        (light_id, connections)
    ) = separated_pair(parse_id, tag("-"), separated_list1(tag(","), parse_id)).parse(input)?;

    Ok((input,
        Connection {light_id, connections}
    ))
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() {
    }
}

