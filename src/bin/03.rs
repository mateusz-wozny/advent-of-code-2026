#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
"; // TODO: Add the test input
const TEST12: &str = "\
#####
#####
#####
#####
#####
"; // TODO: Add the test input
const TEST2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"; // TODO: Add the test input
const TEST22: &str = "\
..#..
.....
#...#
.....
..#..
"; // TODO: Add the test input
const TEST23: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
"; // TODO: Add the test input
const TEST24: &str = "\
#######
#######
#######
#######
#######
#######
#######
"; // TODO: Add the test input
#[derive(PartialEq, Clone, Eq, Hash, PartialOrd, Ord)]
struct Point {
    row: usize,
    col: usize,
}
impl Point {
    fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
    fn manhattan_distance(&self, other: &Self) -> usize {
        self.row.abs_diff(other.row) + self.col.abs_diff(other.col)
    }
    fn is_behind(&self, other: &Self) -> bool {
        other.row >= self.row && other.col >= self.col
    }
}
fn parse_grid<R: BufRead>(reader: R) -> HashSet<Point> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    let positions = (0..lines.len())
        .flat_map(|row| {
            lines[row]
                .chars()
                .positions(|cell| cell == '#')
                .map(|col| Point::new(row, col))
                .collect_vec()
        })
        .collect::<HashSet<Point>>();

    positions
}

fn point_form_square(
    point1: &Point,
    positions: &HashSet<Point>,
    equal_diff: bool,
) -> Vec<[Point; 4]> {
    let mut squares = Vec::new();

    for point2 in positions {
        if point1 == point2 || !point1.is_behind(point2) {
            continue;
        }

        let mean_x = ((point1.row + point2.row) as f32) / 2f32;
        let mean_y = ((point1.col + point2.col) as f32) / 2f32;
        let diff_x = ((point2.row - point1.row) as f32) / 2f32;
        let diff_y = ((point2.col - point1.col) as f32) / 2f32;
        let point3 = Point::new((mean_x - diff_y) as usize, (mean_y + diff_x) as usize);
        let point4 = Point::new((mean_x + diff_y) as usize, (mean_y - diff_x) as usize);

        if equal_diff && diff_x != diff_y {
            continue;
        }

        if positions.contains(&point3)
            && positions.contains(&point4)
            && point3.manhattan_distance(point1) == point3.manhattan_distance(point2)
            && point4.manhattan_distance(point1) == point4.manhattan_distance(point2)
            && point4.manhattan_distance(point1) == point3.manhattan_distance(point2)
        {
            let mut square = [
                point1.clone(),
                point2.clone(),
                point3.clone(),
                point4.clone(),
            ];
            square.sort();
            squares.push(square);
        }
    }

    squares
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let positions = parse_grid(reader);
        let answer = positions
            .par_iter()
            .flat_map(|point| point_form_square(point, &positions, true))
            .collect::<HashSet<_>>();
        Ok(answer.len())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(5, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(30, part1(BufReader::new(TEST12.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    // endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let positions = parse_grid(reader);
        let answer = positions
            .par_iter()
            .flat_map(|point| point_form_square(point, &positions, false))
            .collect::<HashSet<_>>();
        Ok(answer.len())
    }

    assert_eq!(6, part2(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(1, part2(BufReader::new(TEST22.as_bytes()))?);
    assert_eq!(5, part2(BufReader::new(TEST23.as_bytes()))?);
    assert_eq!(196, part2(BufReader::new(TEST24.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
