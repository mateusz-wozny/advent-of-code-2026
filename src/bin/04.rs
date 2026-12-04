#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;

use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"; // TODO: Add the test input
const TEST2: &str = "\
rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r
"; // TODO: Add the test input
const UNKNOWN_COLOR: char = '?';
fn parse_input<R: BufRead>(reader: R) -> Vec<Vec<char>> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    lines
        .iter()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}
fn is_instruction_valid(num_instruction: usize, barcode: &[char]) -> bool {
    for offset in 0..num_instruction {
        let mut valid_instructions = barcode[offset..]
            .iter()
            .step_by(num_instruction)
            .filter(|&&ins| ins != UNKNOWN_COLOR);
        if !valid_instructions.all_equal() {
            return false;
        }
    }
    true
}
fn repair_barcode(barcode: &[char]) -> Option<usize> {
    (1..=barcode.len()).find(|&num_instruction| is_instruction_valid(num_instruction, barcode))
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let barcodes = parse_input(reader);
        barcodes
            .iter()
            .map(|b| repair_barcode(b))
            .sum::<Option<usize>>()
            .context(anyhow!("Failed to find valid instruction counts"))
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(16, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let barcodes = parse_input(reader).into_iter().flatten().collect_vec();
        repair_barcode(&barcodes).context(anyhow!("Failed to find valid instruction counts"))
    }

    assert_eq!(16, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
