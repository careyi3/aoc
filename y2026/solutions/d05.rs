use std::collections::HashSet;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D05;

#[derive(Clone, Copy)]
pub enum Op {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    BackSpace,
}

#[derive(Clone, Copy)]
pub struct Command {
    op: Op,
    a: Option<i32>,
    b: Option<i32>,
}

#[solution(2026, 5)]
impl Solve for D05 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let line = &input[0];
        let mut commands: Vec<Command> = Vec::new();
        for command in line.split(" ") {
            let token = command.trim_start_matches('[').trim_end_matches(']');
            let parsed = if token == "oct" {
                Command {
                    op: Op::Octal,
                    a: None,
                    b: None,
                }
            } else if token == "bksp" {
                Command {
                    op: Op::BackSpace,
                    a: None,
                    b: None,
                }
            } else if let Some(rest) = token.strip_prefix('*') {
                Command {
                    op: Op::Multiply,
                    a: Some(rest.parse()?),
                    b: None,
                }
            } else if let Some(rest) = token.strip_prefix('/') {
                Command {
                    op: Op::Divide,
                    a: Some(rest.parse()?),
                    b: None,
                }
            } else if let Some((from, to)) = token.split_once("->") {
                Command {
                    op: Op::Replace,
                    a: Some(from.parse()?),
                    b: Some(to.parse()?),
                }
            } else {
                Command {
                    op: Op::Append,
                    a: Some(token.parse()?),
                    b: None,
                }
            };
            commands.push(parsed);
        }

        let mut outputs = HashSet::new();
        walk(&mut outputs, &commands, vec![0], 0);

        let mut answer = 0;
        for val in outputs {
            println!("{}", val);
            answer += val.parse::<i32>().unwrap();
        }

        return Ok(answer.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let line = &input[0];
        let mut commands: Vec<Command> = Vec::new();
        for command in line.split(" ") {
            let token = command.trim_start_matches('[').trim_end_matches(']');
            let parsed = if token == "oct" {
                Command {
                    op: Op::Octal,
                    a: None,
                    b: None,
                }
            } else if token == "bksp" {
                Command {
                    op: Op::BackSpace,
                    a: None,
                    b: None,
                }
            } else if let Some(rest) = token.strip_prefix('*') {
                Command {
                    op: Op::Multiply,
                    a: Some(rest.parse()?),
                    b: None,
                }
            } else if let Some(rest) = token.strip_prefix('/') {
                Command {
                    op: Op::Divide,
                    a: Some(rest.parse()?),
                    b: None,
                }
            } else if let Some((from, to)) = token.split_once("->") {
                Command {
                    op: Op::Replace,
                    a: Some(from.parse()?),
                    b: Some(to.parse()?),
                }
            } else {
                Command {
                    op: Op::Append,
                    a: Some(token.parse()?),
                    b: None,
                }
            };
            commands.push(parsed);
        }

        let mut outputs = HashSet::new();
        jog(&mut outputs, &commands, vec![0]);

        let mut answer = 0;
        for val in outputs {
            println!("{}", val);
            answer += val.parse::<i32>().unwrap();
        }

        return Ok(answer.to_string());
    }
}

fn walk(outputs: &mut HashSet<String>, commands: &Vec<Command>, input: Vec<i32>, depth: i32) {
    if depth == 3 {
        outputs.insert(
            input
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join(""),
        );
        return;
    }

    for command in commands {
        let new_input = process(*command, input.clone());
        walk(outputs, commands, new_input, depth + 1);
    }
}

fn jog(outputs: &mut HashSet<String>, commands: &Vec<Command>, input: Vec<i32>) {
    if input.len() > 4
        || outputs.contains(
            &input
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join(""),
        )
    {
        return;
    }

    outputs.insert(
        input
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<String>>()
            .join(""),
    );

    for command in commands {
        let new_input = process(*command, input.clone());
        if new_input == input {
            continue;
        }

        jog(outputs, commands, new_input);
    }
}

fn process(command: Command, input: Vec<i32>) -> Vec<i32> {
    let mut output = vec![];
    match command.op {
        Op::Append => {
            if input.len() == 1 && input[0] == 0 {
                output.push(command.a.unwrap());
            } else {
                output = input;
                output.push(command.a.unwrap());
            }
        }
        Op::Multiply => {
            let mut num: i32 = input
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join("")
                .parse()
                .unwrap();
            num *= command.a.unwrap();
            output = num
                .to_string()
                .chars()
                .map(|x| x.to_digit(10).unwrap() as i32)
                .collect()
        }
        Op::Divide => {
            let mut num: i32 = input
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join("")
                .parse()
                .unwrap();
            num /= command.a.unwrap();
            output = num
                .to_string()
                .chars()
                .map(|x| x.to_digit(10).unwrap() as i32)
                .collect()
        }
        Op::Replace => {
            for c in input {
                if c == command.a.unwrap() {
                    output.push(command.b.unwrap());
                } else {
                    output.push(c);
                }
            }
        }
        Op::Octal => {
            let num: i32 = input
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join("")
                .parse()
                .unwrap();
            let octal = format!("{num:o}");
            output = octal
                .chars()
                .map(|x| x.to_digit(10).unwrap() as i32)
                .collect()
        }
        Op::BackSpace => {
            output = input;
            output.pop();
            if output.len() == 0 {
                output.push(0);
            }
        }
    }
    output
}
