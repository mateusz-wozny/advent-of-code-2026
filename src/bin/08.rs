#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "08"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

struct Password {
    seed: String,
    start: usize,
    length: usize,
}
const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
"; // TODO: Add the test input
const TEST2: &str = "\
Seed: abcde
Password start: 60
Password length: 8
"; // TODO: Add the test input
fn parse_input<R: BufRead>(reader: R) -> Result<Password> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    let seed = &lines[0].replace("Seed: ", "");
    let start = lines[1]
        .replace("Password start: ", "")
        .trim()
        .parse::<usize>()?;
    let length = lines[2]
        .replace("Password length: ", "")
        .trim()
        .parse::<usize>()?;

    Ok(Password {
        seed: seed.to_string(),
        start,
        length,
    })
}
fn generate_password(password: &Password) -> String {
    let seed_chars = password.seed.chars().collect_vec();
    let s = seed_chars.len();
    fn find_smallest_n(s: usize, pos: usize) -> usize {
        let nearest = ((pos - s) * 2).isqrt();
        let expected = s + (nearest * (nearest + 1)) / 2;
        if expected >= pos {
            nearest
        } else {
            nearest + 1
        }
    }
    let mut output = Vec::new();

    for delta in 0..password.length {
        let mut pos = password.start + delta;

        while pos > s {
            let n = find_smallest_n(s, pos);
            let expected = s + (n * (n + 1)) / 2;
            assert!(expected >= pos);
            let k = pos - (s + ((n - 1) * n) / 2);
            pos = 2 * n - k;
        }
        output.push(seed_chars[pos - 1]);
    }

    output.iter().collect()
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        // TODO: Solve Part 1 of the puzzle
        let password = parse_input(reader)?;
        let answer = generate_password(&password);
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!("dceacbed", part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<String> {
        let password = parse_input(reader)?;
        let password1000 = Password {
            start: 100000000000000 + password.start,
            ..password
        };
        let answer = generate_password(&password1000);
        Ok(answer)
    }

    assert_eq!("edebcaac", part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
