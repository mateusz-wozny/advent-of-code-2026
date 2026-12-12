#![allow(unexpected_cfgs)]

use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Neg;

const DAY: &str = "11"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, "p1.txt");
const INPUT_FILE2: &str = concatcp!("input/", DAY, "p2.txt");

const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"; // TODO: Add the test input
const TEST2: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"; // TODO: Add the test input
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add,
    Sub,
    Assign,
}

impl Operation {
    fn inverted(self) -> Self {
        match self {
            Operation::Add => Operation::Sub,
            Operation::Sub => Operation::Add,
            Operation::Assign => Operation::Assign,
        }
    }
}
#[derive(Debug, PartialEq, Clone)]
enum Condition {
    Greater,
    Less,
}
impl Condition {
    fn inverted(self) -> Self {
        match self {
            Condition::Greater => Condition::Less,
            Condition::Less => Condition::Greater,
        }
    }
}
#[derive(Debug, PartialEq, Clone)]
enum Token {
    Identifier(String),
    Literal(isize),
    Operation(Operation),
    Condition(Condition),
    ConditionBlock,
}
impl Token {
    fn inverted(self) -> Self {
        match self {
            Token::Operation(op) => Token::Operation(op.inverted()),
            Token::Literal(lit) => Token::Literal(-lit),
            other => other,
        }
    }
}
#[derive(Debug, Clone)]
struct Instruction {
    tokens: Vec<Token>,
}
#[derive(Debug)]
enum EvalError {
    BadPrefix,
    BadInstruction,
}
fn parse_instruction(instruction_str: &str) -> Instruction {
    let tokens = instruction_str
        .split(" ")
        .filter_map(|part| match part.trim() {
            "" => None,
            ">" => Some(Token::Condition(Condition::Greater)),
            "<" => Some(Token::Condition(Condition::Less)),
            "if" => Some(Token::ConditionBlock),
            x if x.parse::<isize>().is_ok() => Some(Token::Literal(x.parse::<isize>().unwrap())),
            "-" => Some(Token::Operation(Operation::Sub)),
            "+" => Some(Token::Operation(Operation::Add)),
            "=" => Some(Token::Operation(Operation::Assign)),
            ident => Some(Token::Identifier(ident.to_string())),
        })
        .collect();
    Instruction { tokens }
}
fn evaluate_tokens(tokens_array: &[&Token; 3], input: isize) -> isize {
    match tokens_array {
        [Token::Literal(lit), Token::Operation(op), Token::Identifier(_)] => {
            if op == &Operation::Add {
                lit + input
            } else {
                lit - input
            }
        }
        [Token::Identifier(_), Token::Operation(op), Token::Literal(lit)] => {
            if op == &Operation::Add {
                input + lit
            } else {
                input - lit
            }
        }
        _ => panic!("Unknown order of {:?}", tokens_array),
    }
}
fn check_value_holds(cond: &Condition, input: isize, limit: isize) -> bool {
    match cond {
        Condition::Greater => input > limit,
        Condition::Less => input < limit,
    }
}
fn evaluate_instruction(instruction: &Instruction, input: isize) -> Result<isize, EvalError> {
    let [Token::Identifier(_), Token::Operation(Operation::Assign), rest @ ..] =
        instruction.tokens.as_slice()
    else {
        return Err(EvalError::BadPrefix);
    };

    match rest {
        // `x = a op b`
        [a, op, b] => Result::Ok(evaluate_tokens(&[a, op, b], input)),

        // `x = a op b <?> <?> <cond> <literal>`
        [a, op, b, _, _, Token::Condition(cond), Token::Literal(limit)] => {
            let holds = check_value_holds(cond, input, *limit);
            Result::Ok(if holds {
                evaluate_tokens(&[a, op, b], input)
            } else {
                input
            })
        }

        _ => Err(EvalError::BadInstruction),
    }
}
#[derive(Debug, Clone)]
struct Range {
    left: isize,
    right: isize,
}
impl Range {
    fn new(left: isize, right: isize) -> Self {
        Self { left, right }
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.left.max(other.left) <= self.right.min(other.right) + 1
    }
    fn merge(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
        }
    }
    fn intersection(self, other: Self) -> Option<Self> {
        if self.overlaps(&other) {
            Some(Self {
                left: self.left.max(other.left),
                right: self.right.min(other.right),
            })
        } else {
            None
        }
    }
    fn move_range(self, delta: isize) -> Self {
        Self {
            left: self.left + delta,
            right: self.right + delta,
        }
    }
}
impl Neg for Range {
    type Output = Self;

    fn neg(self) -> Self::Output {
        // Negate both components
        Range {
            left: -self.right,
            right: -self.left,
        }
    }
}
fn evaluate_tokens_for_range(tokens_array: &[&Token; 3], range: Range) -> Range {
    match tokens_array {
        [Token::Literal(lit), Token::Operation(op), Token::Identifier(_)] => {
            if op == &Operation::Add {
                range.move_range(*lit)
            } else {
                -range.move_range(*lit)
            }
        }
        [Token::Identifier(_), Token::Operation(op), Token::Literal(lit)] => {
            if op == &Operation::Add {
                range.move_range(*lit)
            } else {
                range.move_range(-lit)
            }
        }
        _ => panic!("Unknown order of {:?}", tokens_array),
    }
}
fn get_condition_range(cond: &Condition, limit: isize) -> Range {
    match cond {
        Condition::Greater => Range {
            left: limit + 1,
            right: isize::MAX,
        },
        Condition::Less => Range {
            left: isize::MIN,
            right: limit - 1,
        },
    }
}
fn get_range_overlapping(cond_range: Range, input: Range) -> Option<Range> {
    input.intersection(cond_range)
}
fn backtrace_instructions(intructions: Vec<Instruction>, input: isize) -> Result<usize, EvalError> {
    let mut queue = Vec::new();
    let mut instructions = intructions;
    fn calculate_new_value(a: &Token, op: &Token, b: &Token, range: Range) -> Range {
        if let Token::Identifier(_) = a {
            evaluate_tokens_for_range(&[a, &(op.clone().inverted()), b], range)
        } else {
            let val = evaluate_tokens_for_range(
                &[
                    &(a.clone().inverted()),
                    &(Token::Operation(Operation::Add)),
                    b,
                ],
                range,
            );
            if let Token::Operation(Operation::Sub) = op {
                -val
            } else {
                val
            }
        }
    }
    queue.push(Range::new(input, input));
    while let Some(current) = instructions.pop() {
        let mut new_queue = Vec::new();
        while let Some(value) = queue.pop() {
            let [Token::Identifier(_), Token::Operation(Operation::Assign), rest @ ..] =
                current.tokens.as_slice()
            else {
                return Err(EvalError::BadPrefix);
            };

            match rest {
                // `x = a op b`
                [a, op, b] => {
                    let new_val = calculate_new_value(a, op, b, value);

                    new_queue.push(new_val);
                }

                // `x = a op b <?> <?> <cond> <literal>`
                [a, op, b, _, _, Token::Condition(cond), Token::Literal(limit)] => {
                    let new_val = calculate_new_value(a, op, b, value.clone());
                    let condition_range = get_condition_range(cond, *limit);
                    let new_limit = match cond {
                        Condition::Greater => limit + 1,
                        Condition::Less => limit - 1,
                    };
                    let neg_condition_range =
                        get_condition_range(&cond.clone().inverted(), new_limit);

                    let new_range_overlapping =
                        get_range_overlapping(condition_range.clone(), new_val);

                    if let Some(range) = new_range_overlapping {
                        new_queue.push(range);
                        if let Some(value) = value.intersection(neg_condition_range) {
                            new_queue.push(value);
                        }
                    } else {
                        if let Some(value) = value.intersection(neg_condition_range) {
                            new_queue.push(value);
                        }
                    }
                }

                _ => return Err(EvalError::BadInstruction),
            };
        }
        let mut merged = Vec::new();
        new_queue.sort_by_key(|r| r.left);
        let mut current = new_queue[0].clone();
        for range in new_queue[1..].iter() {
            if current.overlaps(range) {
                current = current.merge(range.clone());
            } else {
                merged.push(current);
                current = range.clone();
            }
        }
        merged.push(current);

        queue = merged;
    }
    Result::Ok(
        queue
            .iter()
            .map(|r| (r.right - r.left) as usize + 1)
            .sum::<usize>(),
    )
}
fn main() -> Result<()> {
    //region Part 1
    println!("=== Part 1 ===");
    fn calculate_expected_value(instructions: &[Instruction], input: usize) -> usize {
        instructions.iter().fold(input, |input, instruction| {
            evaluate_instruction(instruction, input as isize).unwrap() as usize
        })
    }
    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let lines = reader.lines().map_while(Result::ok).collect_vec();
        let instructions = lines
            .iter()
            .map(|line| parse_instruction(line))
            .collect_vec();
        let answer = calculate_expected_value(&instructions, 2026);
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(3545, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let lines = reader.lines().map_while(Result::ok).collect_vec();
        let instructions = lines
            .iter()
            .map(|line| parse_instruction(line))
            .collect_vec();
        let backtraces = backtrace_instructions(instructions.clone(), 2026).unwrap();

        Ok(backtraces)
    }

    assert_eq!(40, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE2)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
