#![allow(unexpected_cfgs)]

use advent_of_codes::display_grid;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "09"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
...#..
......
F...F.
L..7..
......
...#..
"; // TODO: Add the test input
const TEST12: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"; // TODO: Add the test input
const TEST2: &str = "\
<TEST-INPUT>
"; // TODO: Add the test input
fn parse_input<R: BufRead>(reader: R) -> Vec<Vec<char>> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    lines
        .iter()
        .map(|row| row.chars().collect_vec())
        .collect_vec()
}
fn get_cell(grid: &[Vec<char>], row: Option<usize>, col: Option<usize>) -> Option<char> {
    row.zip(col)
        .and_then(|(row, col)| grid.get(row)?.get(col))
        .copied()
}
const F: Option<char> = Some('F');
const S: Option<char> = Some('7');
const L: Option<char> = Some('L');
const J: Option<char> = Some('J');
const E: Option<char> = Some('.');
const H: Option<char> = Some('-');
const V: Option<char> = Some('|');
const O: Option<char> = Some('#');

fn repair_mainboard(grid: &mut Vec<Vec<char>>) {
    let mut queue = VecDeque::new();

    queue.extend(grid.iter().enumerate().flat_map(|(row_idx, row)| {
        row.iter()
            .positions(|&ch| ch == '.')
            .map(move |col_idx| (row_idx, col_idx))
    }));

    while let Some((row, col)) = queue.pop_front() {
        let left = get_cell(grid, Some(row), col.checked_sub(1));
        let right = get_cell(grid, Some(row), Some(col + 1));
        let up = get_cell(grid, row.checked_sub(1), Some(col));
        let down = get_cell(grid, Some(row + 1), Some(col));

        let before = grid[row][col];
        match (left, up, right, down) {
            (None, None, _, _) => grid[row][col] = 'F',
            (_, None, None, _) => grid[row][col] = '7',
            (None, _, _, None) => grid[row][col] = 'L',
            (_, _, None, None) => grid[row][col] = 'J',

            (F | L | H, None | O | H | L | J, V | L | O | E, L | J | V) => grid[row][col] = '7',
            (E, None, O, E) => grid[row][col] = '7',

            (F | L | H, V | S | F, V | L | O | E, None | O | H | S | F) => grid[row][col] = 'J',
            (F | L | H | E, V | S | F | E, F, S) => grid[row][col] = 'J',
            (F | L | H | E, V | S | F | E, O, None) => grid[row][col] = 'J',

            (S | V | O | None, None | O | H | L | J, S | J | H | E, L) => grid[row][col] = 'F',
            (S | V | O | None, None | O | H | L | J, S | J | H, V | J) => grid[row][col] = 'F',

            (F | L | H, None | E | O, H | S | J, None | E | O) => grid[row][col] = '-',

            _ => {
                display_grid(grid);
                // todo!("{row} {col} {:?}, {:?}, {:?}, {:?}", left, up, right, down)
            }
        }

        if before != grid[row][col] {
            if up == Some('.') {
                queue.push_front((row - 1, col));
            };
            if left == Some('.') {
                queue.push_front((row, col - 1));
            }
        }
    }
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut grid = parse_input(reader);
        repair_mainboard(&mut grid);
        display_grid(&grid);
        let answer = 0;
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    // assert_eq!(290521, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(1853455, part1(BufReader::new(TEST12.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        Ok(0)
    }

    assert_eq!(0, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
