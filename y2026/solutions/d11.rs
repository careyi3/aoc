use std::collections::BTreeMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

use crate::solutions::d11::{
    Ops::{ADD, SUBTRACT},
    Rels::{GREATERTHAN, LESSTHAN},
};

pub struct D11;

enum Ops {
    ADD,
    SUBTRACT,
}

enum Rels {
    LESSTHAN,
    GREATERTHAN,
}

struct Instruction {
    op: Ops,
    value: i64,
    condition: Option<Rels>,
    condition_val: Option<i64>,
}

#[solution(2026, 11)]
impl Solve for D11 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let instructions = parse(input);

        let mut acc = 2026;
        for instruction in instructions {
            acc = process(instruction, acc);
        }

        return Ok(acc.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let instructions = parse(input);

        let mut accs: Vec<(i64, i64, i64)> =
            vec![(-1_000_000_000_000_000, 1_000_000_000_000_000, 1)];
        for instruction in instructions {
            let mut next: Vec<(i64, i64, i64)> = vec![];
            for (low, hi, count) in accs {
                let val = instruction.condition_val.unwrap_or(0);
                let (run, stay) = match instruction.condition {
                    None => ((low, hi), (1, 0)),
                    Some(LESSTHAN) => ((low, hi.min(val - 1)), (low.max(val), hi)),
                    Some(GREATERTHAN) => ((low.max(val + 1), hi), (low, hi.min(val))),
                };
                if stay.0 <= stay.1 {
                    next.push((stay.0, stay.1, count));
                }
                if run.0 <= run.1 {
                    let a = apply(&instruction, run.0);
                    let b = apply(&instruction, run.1);
                    next.push((a.min(b), a.max(b), count));
                }
            }

            let mut deltas: BTreeMap<i64, i64> = BTreeMap::new();
            for (low, hi, count) in next {
                *deltas.entry(low).or_insert(0) += count;
                *deltas.entry(hi + 1).or_insert(0) -= count;
            }
            accs = vec![];
            let mut total = 0;
            let mut start = 0;
            for (point, delta) in deltas {
                if total != 0 {
                    accs.push((start, point - 1, total));
                }
                total += delta;
                start = point;
            }
        }

        let mut sum = 0;
        for (lo, hi, count) in accs {
            if lo <= 2026 && 2026 <= hi {
                sum += count;
            }
        }

        return Ok(sum.to_string());
    }
}

fn parse(input: Vec<String>) -> Vec<Instruction> {
    let mut instructions = vec![];

    for line in input {
        let tokens: Vec<&str> = line.split(" ").collect();
        let (op, value) = if tokens[3] == "+" {
            (ADD, tokens[4].parse::<i64>().unwrap())
        } else {
            (SUBTRACT, tokens[2].parse::<i64>().unwrap())
        };
        let (condition, condition_val) = if tokens.len() > 5 {
            let rel = if tokens[7] == "<" {
                LESSTHAN
            } else {
                GREATERTHAN
            };
            (Some(rel), Some(tokens[8].parse::<i64>().unwrap()))
        } else {
            (None, None)
        };
        instructions.push(Instruction {
            op,
            value,
            condition,
            condition_val,
        });
    }

    instructions
}

fn process(instruction: Instruction, acc: i64) -> i64 {
    if instruction.condition.is_some() {
        let val = instruction.condition_val.unwrap();
        match instruction.condition.unwrap() {
            LESSTHAN => {
                if acc > val {
                    return acc;
                }
            }
            GREATERTHAN => {
                if acc < val {
                    return acc;
                }
            }
        }
    }

    match instruction.op {
        ADD => acc + instruction.value,
        SUBTRACT => instruction.value - acc,
    }
}

fn apply(instruction: &Instruction, acc: i64) -> i64 {
    match instruction.op {
        ADD => acc + instruction.value,
        SUBTRACT => instruction.value - acc,
    }
}
