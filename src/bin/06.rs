#![allow(unexpected_cfgs)]

use advent_of_codes::counter;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "06"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"; // TODO: Add the test input
const TEST2: &str = "\
<TEST-INPUT>
"; // TODO: Add the test input
fn parse_input<R: BufRead>(reader: R) -> Result<HashMap<usize, Vec<usize>>> {
    let lines = reader.lines().map_while(Result::ok);
    let mut output: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in lines {
        let (left, right) = line.split_once("-").ok_or(anyhow!("Line unparsable"))?;
        let left = left.parse::<usize>()?;
        let right = right
            .split(",")
            .map(|n| n.parse::<usize>().map_err(anyhow::Error::msg))
            .collect::<Result<Vec<usize>>>()?;
        (output.entry(left).or_default()).extend(&right);
        for value in right {
            (output.entry(value).or_default()).push(left);
        }
    }
    Ok(output)
}
fn build_adjacency(input: &HashMap<usize, Vec<usize>>) -> Vec<Vec<usize>> {
    let nodes: Vec<usize> = input.keys().copied().sorted().collect();
    let idx: HashMap<usize, usize> = nodes.iter().enumerate().map(|(i, &n)| (n, i)).collect();
    let n = nodes.len();
    let mut dist = vec![vec![usize::MAX; n]; n];

    for (s, &start) in nodes.iter().enumerate() {
        let row = &mut dist[s];
        row[s] = 0;
        let mut q = VecDeque::from([start]);
        while let Some(u) = q.pop_front() {
            let du = row[idx[&u]];
            for &v in &input[&u] {
                let vi = idx[&v];
                if row[vi] == usize::MAX {
                    row[vi] = du + 1;
                    q.push_back(v);
                }
            }
        }
    }
    dist
}

fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let input = parse_input(reader)?;
        let adj = build_adjacency(&input);
        let shape = (adj
            .iter()
            .filter(|vec| vec.iter().sum::<usize>() > 0)
            .collect_vec()
            .len())
        .isqrt();
        let mut expected_count = HashMap::new();
        expected_count.insert(0, 1);
        for dist in 1..=shape / 2 {
            expected_count.insert(dist, dist * 4);
            expected_count.insert(shape - dist, dist * 4);
        }

        let (answer, _) = adj
            .iter()
            .enumerate()
            .min_by_key(|(_, vec)| {
                let c = counter(vec);
                c.len()
            })
            .ok_or(anyhow!("Not match"))?;
        Ok(answer + 1)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(6, part1(BufReader::new(TEST.as_bytes()))?);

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
