#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "05"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");
const MAX_VALUE: usize = 9999;
const TEST: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
"; // TODO: Add the test input
const TEST2: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
"; // TODO: Add the test input
#[derive(Debug, PartialEq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}
fn char_to_digit(char_value: &char) -> usize {
    char_value.to_digit(10).unwrap() as usize
}
impl FromStr for Button {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars: Vec<char> = s.chars().collect();
        let out = match chars.as_slice() {
            ['[', d @ '0'..='9', ']'] => Button::Append(char_to_digit(d)),
            ['[', '*', d @ '0'..='9', ']'] => Button::Multiply(char_to_digit(d)),
            ['[', '/', d @ '0'..='9', ']'] => {
                let d = char_to_digit(d);
                if d != 0 {
                    Button::Divide(d)
                } else {
                    return Err("Division by zero".to_string());
                }
            }
            ['[', a @ '0'..='9', '-', '>', b @ '0'..='9', ']'] => {
                Button::Replace(char_to_digit(a), char_to_digit(b))
            }
            ['[', 'o', 'c', 't', ']'] => Button::Octal,
            ['[', 'b', 'k', 's', 'p', ']'] => Button::Backspace,
            _ => return Err(format!("Unknown button {}", s)),
        };
        Result::Ok(out)
    }
}
fn map_digits(input: usize, base: usize, digit_mapper: impl Fn(usize) -> usize) -> usize {
    let mut quotient = input;
    let mut result = 0;
    let mut exp = 0;
    if input == 0 {
        return digit_mapper(input);
    }
    while quotient > 0 {
        let remainder = quotient % base;

        result += digit_mapper(remainder) * (10usize.pow(exp));
        quotient /= base;
        exp += 1;
    }
    result
}
fn replace_digit(input: usize, a: usize, b: usize) -> usize {
    map_digits(input, 10, |input| if input == a { b } else { input })
}
fn base10_to_base8(input: usize) -> usize {
    map_digits(input, 8, |input| input)
}
fn keep_if_fits(new_number: usize, input: usize) -> usize {
    if new_number > MAX_VALUE {
        input
    } else {
        new_number
    }
}

impl Button {
    fn apply(&self, input: usize) -> usize {
        let output = match self {
            Button::Append(a) => input * 10 + a,
            Button::Multiply(a) => input * a,
            Button::Divide(a) => input / a,
            Button::Replace(a, b) => replace_digit(input, *a, *b),
            Button::Octal => base10_to_base8(input),
            Button::Backspace => input / 10,
        };
        keep_if_fits(output, input)
    }
}

fn parse_input<R: BufRead>(reader: R) -> Result<Vec<Button>, String> {
    reader
        .lines()
        .map_while(Result::ok)
        .next()
        .ok_or("No line found")?
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect()
}
fn apply_all_buttons(buttons: &[Button], input: usize) -> Vec<usize> {
    buttons
        .iter()
        .map(|button| button.apply(input))
        .collect_vec()
}
fn press_buttons(buttons: &[Button], iterations: usize) -> usize {
    let mut numbers = HashSet::new();
    numbers.insert(0);

    for iter in 0..iterations {
        let new_numbers: HashSet<_> = numbers
            .iter()
            .flat_map(|&input| apply_all_buttons(buttons, input))
            .collect();
        if new_numbers.len() == numbers.len() {
            println!("Stopping at {} iteration", iter);
            break;
        }
        numbers = new_numbers;
    }
    numbers.iter().sum()
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let buttons = parse_input(reader).map_err(anyhow::Error::msg)?;

        Ok(press_buttons(&buttons, 3))
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(4268, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let buttons = parse_input(reader).map_err(anyhow::Error::msg)?;

        Ok(press_buttons(&buttons, 100000))
    }

    assert_eq!(35332647, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_str() {
        assert_eq!(Button::from_str("[9]").unwrap(), Button::Append(9));
        assert_eq!(Button::from_str("[*9]").unwrap(), Button::Multiply(9));
        assert_eq!(Button::from_str("[/9]").unwrap(), Button::Divide(9));
        assert_eq!(Button::from_str("[1->2]").unwrap(), Button::Replace(1, 2));
        assert_eq!(Button::from_str("[oct]").unwrap(), Button::Octal);
        assert_eq!(Button::from_str("[bksp]").unwrap(), Button::Backspace);
    }
    #[test]
    fn test_replace_a_with_b() {
        assert_eq!(replace_digit(101, 1, 8), 808);
        assert_eq!(replace_digit(0, 0, 5), 5);
    }

    #[test]
    fn test_base10_to_base8() {
        assert_eq!(base10_to_base8(123), 173);
    }
    #[test]
    fn test_keep_if_fits() {
        assert_eq!(keep_if_fits(8192 * 2, 8192), 8192);
    }
}
