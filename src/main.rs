use std::env;
use std::process;

use utils::harness::{find, Kind};

extern crate y2015;
extern crate y2016;
extern crate y2017;
extern crate y2018;
extern crate y2025;
extern crate y2026;

fn main() {
    let (year, day, part, input) = parse_args();
    let path = format!("./inputs/{}/{:02}/{}", year, day, input);

    let kind = if cfg!(feature = "animate") && utils::env_flag("AOC_ANIMATE") {
        Kind::Animation
    } else {
        Kind::Solution
    };
    let entry = find(kind, year, day).unwrap_or_else(|| {
        eprintln!("error: no {} registered for {} day {:02}", kind, year, day);
        process::exit(1);
    });

    match (entry.solve)(part, input, path) {
        Ok(answer) => println!("Answer:\t{}", answer),
        Err(error) => {
            eprintln!("error: {:#}", error);
            process::exit(1);
        }
    }
}

fn parse_args() -> (i32, u32, i32, String) {
    let mut args: Vec<String> = env::args().collect();
    let year_num;
    let day_num;
    let part_num;
    let input;

    if args.len() == 2 {
        args = args[1].split(' ').map(|v| v.to_string()).collect();
    } else {
        args.remove(0);
    }

    match args.len() {
        4 => {
            year_num = match args[0].parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("error: year argument not an integer");
                    help();
                    process::exit(1)
                }
            };
            day_num = match args[1].parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("error: day argument not an integer");
                    help();
                    process::exit(1)
                }
            };
            part_num = match args[2].parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("error: part argument not an integer");
                    help();
                    process::exit(1)
                }
            };
            input = match &args[3][..] {
                "sample" => "sample".to_string(),
                "input" => "input".to_string(),
                _ => {
                    eprintln!("error: invalid input type");
                    help();
                    process::exit(1)
                }
            }
        }
        _ => {
            help();
            process::exit(1)
        }
    }

    return (year_num, day_num, part_num, input);
}

fn help() {
    println!(
        "usage:
aoc <year> <day> <part> {{sample|input}}"
    );
}
