#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use rayon::iter::IntoParallelIterator;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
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
    shelters: Vec<Position>,
    paths: Vec<Position>,
}
fn parse_input<R: BufRead>(reader: &mut R) -> Result<Vec<Grid>> {
    let mut buffer = String::new();
    reader.read_to_string(&mut buffer)?;

    let mut output = Vec::new();

    for region in buffer.replace("\r", "").split("\n\n") {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut paths = Vec::new();

        for (row_idx, row) in region.split("\n").enumerate() {
            for (col_idx, ch) in row.chars().enumerate() {
                let position = (row_idx, col_idx);
                match ch {
                    '@' => robots.push(position),
                    'S' => {
                        shelters.push(position);
                    }
                    '.' => {
                        paths.push(position);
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
fn find_shortest_paths_bfs(
    robot: &Position,
    available_paths: &HashSet<Position>,
    shelters: &[Position],
) -> Option<usize> {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    let start = robot;

    if shelters.contains(robot) {
        return Some(0);
    }

    queue.push_back((*start, 0));
    visited.insert(*start);

    while let Some(((x, y), length)) = queue.pop_front() {
        for (dx, dy) in get_deltas() {
            let new_position = (x.strict_add_signed(dx), y.strict_add_signed(dy));
            if !available_paths.contains(&new_position) {
                continue;
            }

            if visited.contains(&new_position) {
                continue;
            }
            if shelters.contains(&new_position) {
                return Some(length + 1);
            }
            queue.push_back((new_position, length + 1));
            visited.insert(new_position);
        }
    }

    None
}
fn find_shortest_path_for_robots(
    robot: &[Position],
    available: &HashSet<Position>,
    shelters: &[Position],
) -> Option<usize> {
    let distances_map: HashMap<Position, usize> = available
        .iter()
        .map(|path| {
            let distance = find_shortest_paths_bfs(path, &available, shelters);

            (*path, distance.unwrap())
        })
        .collect();

    // Farthest robot from its nearest shelter: never overestimates the moves left.
    let h = |positions: &[Position]| -> usize {
        positions
            .iter()
            .map(|pos| distances_map[pos])
            .max()
            .unwrap_or(0)
    };

    let start = robot.to_vec();
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut open = BinaryHeap::from([Reverse((h(&start), 0, start))]);

    while let Some(Reverse((_, count, positions))) = open.pop() {
        if positions.iter().all(|p| shelters.contains(p)) {
            return Some(count);
        }

        for (dx, dy) in get_deltas() {
            let new_positions: Vec<Position> = positions
                .iter()
                .map(
                    |&(x, y)| match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                        (Some(nx), Some(ny)) if available.contains(&(nx, ny)) => (nx, ny),
                        _ => (x, y),
                    },
                )
                .collect();

            let new_count = count + 1;
            if best.get(&new_positions).is_none_or(|&old| new_count < old) {
                best.insert(new_positions.clone(), new_count);
                let priority = new_count + h(&new_positions);
                open.push(Reverse((priority, new_count, new_positions)));
            }
        }
    }

    None
}

fn find_shortest_path_for_grid(grid: &Grid) -> Option<usize> {
    let available: HashSet<Position> = grid
        .robots
        .iter()
        .chain(&grid.paths)
        .chain(&grid.shelters)
        .copied()
        .collect();

    grid.robots
        .iter()
        .map(|robot| find_shortest_path_for_robots(&[*robot], &available, &grid.shelters))
        .sum::<Option<usize>>()
}
fn find_shortest_path_for_gridp2(grid: &Grid) -> Option<usize> {
    let Grid {
        robots,
        shelters,
        paths,
    } = grid;
    let available: HashSet<Position> = robots
        .iter()
        .chain(paths)
        .chain(shelters)
        .copied()
        .collect();
    find_shortest_path_for_robots(robots, &available, shelters)
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut reader = reader;
        let grids = parse_input(&mut reader)?;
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
        // let grid = grids[2].clone();
        // dbg!(find_shortest_path_for_gridp2(grid));
        let answer = grids
            .into_par_iter()
            .map(|g| find_shortest_path_for_gridp2(&g))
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
