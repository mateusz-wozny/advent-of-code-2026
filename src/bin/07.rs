#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "07"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"; // TODO: Add the test input
const TEST2: &str = "\
<TEST-INPUT>
"; // TODO: Add the test input
#[derive(Debug, Eq, Hash, PartialEq, Clone)]
enum Location {
    At(isize, isize),
    From(String, (isize, isize)),
    Between(String, String),
}
fn convert_comma_separated_to_isize(word: &str) -> Result<Vec<isize>> {
    word.split(",")
        .map(|s| s.trim().parse::<isize>().map_err(anyhow::Error::msg))
        .collect()
}

fn parse_line(line: &str) -> Result<(String, Location)> {
    if let Some((node, coords)) = line.split_once(" is at") {
        let coords = convert_comma_separated_to_isize(coords)?;

        Ok((node.trim().to_string(), Location::At(coords[0], coords[1])))
    } else if let Some((node, between)) = line.split_once(" is between ") {
        let (between1, between2) = between
            .trim()
            .split_once(" and ")
            .ok_or(anyhow!("Unparsable {}", between))?;
        Ok((
            node.trim().to_string(),
            Location::Between(between1.trim().to_string(), between2.trim().to_string()),
        ))
    } else if let Some((node, from)) = line.split_once(" is ") {
        let (dist, from_node) = from
            .trim()
            .split_once(" from ")
            .ok_or(anyhow!("Unparsable {}", from))?;
        let dist = convert_comma_separated_to_isize(dist)?;

        Ok((
            node.trim().to_string(),
            Location::From(from_node.trim().to_string(), (dist[0], dist[1])),
        ))
    } else {
        Err(anyhow!("Failed to parse {}", line))
    }
}

fn find_position_of(
    locations: &HashMap<String, Vec<Location>>,
    position: String,
) -> (isize, isize) {
    fn dfs(
        state: &str,
        locations: &HashMap<String, Vec<Location>>,
        memo: &mut HashMap<String, (isize, isize)>,
    ) -> (isize, isize) {
        // Return the cached answer if this state was already solved.
        if let Some(&answer) = memo.get(state) {
            return answer;
        }
        let mut answers = Vec::new();
        if locations
            .get(state)
            .is_some_and(|locations| !locations.is_empty())
        {
            for location in locations[state].iter() {
                let answer = match location {
                    Location::At(x, y) => return (*x, *y),
                    Location::From(from_node, (dx, dy)) => {
                        let (x, y) = dfs(from_node, locations, memo);
                        (x + dx, y + dy)
                    }
                    Location::Between(node1, node2) => {
                        let (x1, y1) = dfs(node1, locations, memo);
                        let (x2, y2) = dfs(node2, locations, memo);
                        ((x1 + x2) / 2, (y1 + y2) / 2)
                    }
                };
                answers.push(answer);
            }
        }

        // Cache the result before returning it.
        memo.insert(state.to_string(), answers[0]);

        answers[0]
    }

    let mut memo = HashMap::new();
    dfs(&position, locations, &mut memo)
}

fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        // TODO: Solve Part 1 of the puzzle
        let lines = reader.lines().map_while(Result::ok);
        let locations = lines
            .map(|line| parse_line(&line).unwrap())
            .into_group_map();
        let (x, y) = find_position_of(&locations, "SHOVEL".to_string());
        let answer = format!("{},{}", x, y);
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(
        "10185,13797".to_string(),
        part1(BufReader::new(TEST.as_bytes()))?
    );

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<String> {
        let lines = reader.lines().map_while(Result::ok);
        let locations = lines
            .map(|line| parse_line(&line).unwrap())
            .into_group_map();

        let (x, y) = find_position_of(&locations, "X".to_string());
        let answer = format!("{},{}", x, y);
        Ok(answer)
    }

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
