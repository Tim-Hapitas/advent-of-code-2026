use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

const DATA_PATH: &str = "input_data/input.txt";
const DISPLAY_MAX: u32 = 9999;

fn main() {
    let input = fs::read_to_string(DATA_PATH).expect("Should be able to read input file");
    let commands = parse_input(&input);

    let answert_part_one: u64 = explore_state_space(&commands, Some(3u32), false)
        .into_iter()
        .map(u64::from)
        .sum();
    println!("The answer to part one is: {answert_part_one}");

    let answer_part_two: u64 = explore_state_space(&commands, None, true)
        .into_iter()
        .map(u64::from)
        .sum();
    println!("The answer to part one two is: {answer_part_two}");
}

fn parse_input(input: &str) -> Vec<Command> {
    input
        .split_whitespace()
        .map(|block| {
            let token = block
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or_else(|| panic!("failed to parse input block {block}"));
            parse_token(token)
        })
        .collect()
}

fn parse_token(token: &str) -> Command {
    if let Some(val) = token.strip_prefix('*') {
        Command::Mult(parse_num(val, token))
    } else if let Some(val) = token.strip_prefix('/') {
        Command::Div(parse_num(val, token))
    } else if let Some((old, new)) = token.split_once("->") {
        Command::Replace(parse_num(old, token), parse_num(new, token))
    } else if token == "oct" {
        Command::Oct
    } else if token == "bksp" {
        Command::Bksp
    } else {
        Command::Append(parse_num(token, token))
    }
}

fn parse_num<T: FromStr>(s: &str, token: &str) -> T {
    s.parse()
        .unwrap_or_else(|_| panic!("failed to parse {s:?} in [{token}]"))
}

#[derive(PartialEq, Debug)]
enum Command {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Command {
    fn apply(&self, display: u32) -> u32 {
        match *self {
            Self::Append(val) => display * 10u32.pow(count_digits(val)) + val,
            Self::Mult(val) => display * val,
            Self::Div(val) => display / val,
            Self::Replace(old, new) => replace_digits(display, old, new),
            Self::Oct => to_octal_u32(display).expect("overflowed u32 in octal conversion"),
            Self::Bksp => display / 10,
        }
    }
}

fn count_digits(val: u32) -> u32 {
    // have to check this manually because ilog10() is singular at 0
    if val == 0 { 1 } else { val.ilog10() + 1 }
}

fn digit_at(val: u32, pos: u32) -> u8 {
    ((val / 10u32.pow(pos)) % 10) as u8
}

fn replace_digits(val: u32, old: u8, new: u8) -> u32 {
    let mut result = val;
    for pos in 0..count_digits(val) {
        if digit_at(val, pos) == old {
            let place = 10u32.pow(pos);
            result = result - old as u32 * place + new as u32 * place;
        }
    }
    result
}

// I had to google how to do this conversion lol
fn to_octal_u32(mut n: u32) -> Option<u32> {
    let mut result = 0u32;
    let mut place = 1u32;

    while n > 0 {
        let digit = n % 8;
        result = result.checked_add(digit.checked_mul(place)?)?;
        n /= 8;
        place = place.checked_mul(10).unwrap_or(0);
    }

    Some(result)
}

// this explores the space of possible microwave cook times.
// this is basically treating the state space as a graph that we map out starting from 0.
// i wrote this to solve part 1 and 2, in part 1 i just explore the sub-space of state space reachable in max_presses = 3 button presses.
// in part 2 i enable the value guard on the display and just explore until we have seen every possible number
fn explore_state_space(
    buttons: &[Command],
    max_presses: Option<u32>,
    safety_enabled: bool,
) -> HashSet<u32> {
    let mut visited = HashSet::from([0]);
    let mut unexplored = vec![0];
    let mut presses = 0u32;

    while !unexplored.is_empty() && max_presses.is_none_or(|max| presses < max) {
        let mut next_unexplored = Vec::new();

        for state in unexplored {
            for command in buttons {
                let next_state = command.apply(state);
                if safety_enabled && next_state > DISPLAY_MAX {
                    continue;
                }
                if visited.insert(next_state) {
                    next_unexplored.push(next_state)
                }
            }
        }
        unexplored = next_unexplored;
        presses += 1;
    }
    visited
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser() {
        let truth = Vec::from([
            Command::Replace(0, 7),
            Command::Div(2),
            Command::Append(1),
            Command::Mult(8),
            Command::Replace(1, 9),
            Command::Oct,
            Command::Mult(7),
            Command::Bksp,
            Command::Append(3),
        ]);

        let input = fs::read_to_string(DATA_PATH).unwrap();
        assert_eq!(truth, parse_input(&input));
    }

    #[test]
    fn test_digit_helpers() {
        assert_eq!(replace_digits(1015, 1, 9), 9095);
        assert_eq!(replace_digits(0, 0, 7), 7);
        assert_eq!(replace_digits(15, 1, 0), 5);
        assert_eq!(to_octal_u32(64), Some(100));
        assert_eq!(to_octal_u32(9999), Some(23417));
    }
}
