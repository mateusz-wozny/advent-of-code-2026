#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use rayon::iter::IntoParallelIterator;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "10"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"; // TODO: Add the test input
const TEST2: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"; // TODO: Add the test input
type Position = (usize, usize);
#[derive(Debug, Clone)]
struct Grid {
    robots: Vec<Position>,
    shelters: HashSet<Position>,
    paths: HashSet<Position>,
}
fn parse_input<R: BufRead>(reader: &mut R) -> Result<Vec<Grid>> {
    let mut buffer = String::new();
    reader.read_to_string(&mut buffer)?;

    let mut output = Vec::new();

    for region in buffer.replace("\r", "").split("\n\n") {
        let mut robots = Vec::new();
        let mut shelters = HashSet::new();
        let mut paths = HashSet::new();

        for (row_idx, row) in region.split("\n").enumerate() {
            for (col_idx, ch) in row.chars().enumerate() {
                let position = (row_idx, col_idx);
                match ch {
                    '@' => robots.push(position),
                    'S' => {
                        shelters.insert(position);
                    }
                    '.' => {
                        paths.insert(position);
                    }
                    _ => {}
                };
            }
        }
        output.push(Grid {
            robots,
            shelters,
            paths,
        });
    }
    Ok(output)
}
fn get_deltas() -> Vec<(isize, isize)> {
    vec![(0, 1), (-1, 0), (1, 0), (0, -1)]
}
fn find_shortest_path_for_robots(
    robot: Vec<Position>,
    paths: &HashSet<Position>,
    shelters: &HashSet<Position>,
) -> Option<usize> {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    let mut available_paths: HashSet<_> = paths.union(shelters).collect();
    for pos in robot.iter() {
        available_paths.insert(pos);
    }
    queue.push_back((robot.clone(), 0));
    visited.insert(robot.clone());

    while let Some((positions, length)) = queue.pop_front() {
        for (dx, dy) in get_deltas() {
            let mut new_positions = Vec::new();
            for (x, y) in &positions {
                let new_position = (x.strict_add_signed(dx), y.strict_add_signed(dy));
                if available_paths.contains(&new_position) {
                    new_positions.push(new_position);
                } else {
                    new_positions.push((*x, *y));
                }
            }

            if visited.contains(&new_positions) {
                continue;
            }
            if new_positions.iter().all(|pos| shelters.contains(pos)) {
                return Some(length + 1);
            }
            queue.push_back((new_positions.clone(), length + 1));
            visited.insert(new_positions);
        }
    }

    None
}

fn find_shortest_path_for_grid(grid: &Grid) -> Option<usize> {
    grid.robots
        .iter()
        .map(|robot| {
            let s = find_shortest_path_for_robots(vec![*robot], &grid.paths, &grid.shelters);
            println!("Found {:?}", s);
            s
        })
        .sum::<Option<usize>>()
}
fn find_shortest_path_for_gridp2(grid: Grid) -> Option<usize> {
    let Grid {
        robots,
        shelters,
        paths,
    } = grid;
    find_shortest_path_for_robots(robots, &paths, &shelters)
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut reader = reader;
        let grids = parse_input(&mut reader)?;
        println!("grids {}", grids.len());
        let answer = grids
            .par_iter()
            .map(|g| {
                let s = find_shortest_path_for_grid(g);
                s
            })
            .product::<Option<_>>()
            .ok_or_else(|| anyhow!("Failed to find shortest paths"))?;
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(48384, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    // //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut reader = reader;
        let grids = parse_input(&mut reader)?;
        println!("grids {}", grids.len());
        // let grid = grids[2].clone();
        // dbg!(find_shortest_path_for_gridp2(grid));
        let answer = grids
            .into_par_iter()
            .map(|g| {
                let s = find_shortest_path_for_gridp2(g);
                println!("Found {:?}", s);
                s
            })
            .product::<Option<_>>()
            .ok_or_else(|| anyhow!("Failed to find shortest paths"))?;
        Ok(answer)
    }

    assert_eq!(21 * 16 * 34, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
