#![allow(unexpected_cfgs)]

use advent_of_codes::counter;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "01"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"; // TODO: Add the test input
const TEST2: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"; // TODO: Add the test input
fn parse_input<R: BufRead>(reader: R) -> Result<Vec<usize>> {
    let lines = reader.lines().map_while(Result::ok).collect_vec();
    lines
        .iter()
        .map(|n| n.parse::<usize>().map_err(anyhow::Error::msg))
        .collect::<Result<Vec<_>>>()
}

fn top_k<K: Ord>(
    counts: &HashMap<usize, usize>,
    k: usize,
    key: impl Fn(usize, usize) -> K,
) -> Vec<K> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for (&number, &count) in counts {
        heap.push(key(count, number));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_vec()
}

fn most_frequent(counts: &HashMap<usize, usize>, k: usize) -> Vec<usize> {
    top_k(counts, k, |c, n| Reverse((c, n)))
        .into_iter()
        .map(|Reverse((_, n))| n)
        .collect()
}

fn least_frequent(counts: &HashMap<usize, usize>, k: usize) -> Vec<usize> {
    top_k(counts, k, |c, n| (c, n))
        .into_iter()
        .map(|(_, n)| n)
        .collect()
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let numbers = parse_input(reader)?;
        let counts = counter(&numbers);
        let k_largest = most_frequent(&counts, 3);
        let answer = k_largest.iter().product();
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let numbers = parse_input(reader)?;
        let counts = counter(&numbers);
        let k_largest = least_frequent(&counts, 3);
        let answer = k_largest.iter().product();
        Ok(answer)
    }

    assert_eq!(193050, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
