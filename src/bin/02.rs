#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::LazyLock;

const DAY: &str = "02"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
roygbv
"; // TODO: Add the test input
const TEST12: &str = "\
vbgyor
"; // TODO: Add the test input
const TEST13: &str = "\
vvvvvv
"; // TODO: Add the test input
static CHAR2NUMBER: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    HashMap::from_iter([
        //roygbv
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ])
});
const TEST2: &str = "\
roygbvroygbvroygbv
"; // TODO: Add the test input
fn parse_input<R: BufRead>(reader: R) -> Vec<usize> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    assert!(lines.len() == 1);
    let row = &lines[0];
    row.chars().map(|ch| CHAR2NUMBER[&ch]).collect_vec()
}
fn calculate_distance(input: &[usize]) -> usize {
    input
        .iter()
        .fold((0usize, 0), |(acc, current), &pos| {
            (
                if current == pos {
                    acc + 6
                } else {
                    acc + (pos + 6 - current) % 6
                },
                pos,
            )
        })
        .0
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let input = parse_input(reader);
        let input = input.into_iter().map(|num| num % 6).collect_vec();
        let answer = calculate_distance(&input);
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(11, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(30, part1(BufReader::new(TEST12.as_bytes()))?);
    assert_eq!(35, part1(BufReader::new(TEST13.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    fn calculate_best_rearrange(input: &[usize]) -> usize {
        let mut counts = [0; 6];
        for &num in input {
            counts[num] += 1;
        }
        let mut answer = 0;
        let mut prev = 0;
        for num in [0, 5, 4, 3, 2, 1] {
            let c = counts[num];
            if c > 0 {
                if prev == num {
                    answer += 6;
                } else {
                    answer += (num + 6 - prev) % 6;
                }
                answer += (c - 1) * 6;

                prev = num;
            }
        }
        answer
    }
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let input: Vec<usize> = parse_input(reader);

        Ok(calculate_best_rearrange(&input))
    }

    assert_eq!(103, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
