use nom::branch::alt;
use crate::Key;
use nom::{IResult, Parser};
use nom::sequence::{preceded, delimited, separated_pair};
use nom::character::complete::{space0, char,one_of};
use nom::combinator::map;
use nom::multi::separated_list0;
use nom::bytes::complete::tag;

fn from_dec(input: char) -> u64 {
  match input {
      '0' => 0,
      '1' => 1,
      '2' => 2,
      '3' => 3,
      '4' => 4,
      '5' => 5,
      '6' => 6,
      '7' => 7,
      '8' => 8,
      '9' => 9,
      _ => panic!("Unrecognized character {}", input)
  }
}

fn digit(input: &str) -> IResult<&str, u64> {
    map(one_of("0123456789"), from_dec).parse(input)
}

fn append(input: &str) -> IResult<&str, Key> {
    map(digit, Key::Append).parse(input)
}

fn multiply(input: &str) -> IResult<&str, Key> {
    map(preceded(char('*'), digit), Key::Multiply).parse(input)
}

fn divide(input: &str) -> IResult<&str, Key> {
    map(preceded(char('/'), digit), Key::Divide).parse(input)
}

fn replace(input: &str) -> IResult<&str, Key> {
    map(separated_pair(digit, tag("->"), digit), |(a,b)|Key::Replace(a, b)).parse(input)
}

fn oct(input: &str) -> IResult<&str, Key> {
    map(tag("oct"), |_| Key::Oct).parse(input)
}

fn bksp(input: &str) -> IResult<&str, Key> {
    map(tag("bksp"), |_| Key::Bksp).parse(input)
}

fn key(input: &str) -> IResult<&str, Key> {
    delimited(char('['), alt((replace, multiply, divide, oct, bksp, append)), char(']')).parse(input)
}

pub fn keys(input: &str) -> IResult<&str, Vec<Key>> {
    separated_list0(space0, key).parse(input)
}

#[cfg(test)]
mod tests {
    use crate::{parser::keys, *};

    #[test]
    fn test_parse() {
        let (rem, parsed) = keys("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();

        assert_eq!(rem, "");
        assert_eq!(
            parsed,
            vec![
                Key::Append(9),
                Key::Multiply(9),
                Key::Divide(2),
                Key::Replace(1, 9),
                Key::Oct,
                Key::Bksp,
            ]
        );
    }
}

