use std::time::Instant;

pub use inventory;
pub use proc_macros::{animation, solution};

pub trait Solve {
    fn part1(input: String, path: &str) -> anyhow::Result<String>;
    fn part2(input: String, path: &str) -> anyhow::Result<String>;
    fn solve(part: i32, input: String, path: String) -> anyhow::Result<String> {
        let now = Instant::now();
        let answer = match part {
            1 => Self::part1(input, &path),
            2 => Self::part2(input, &path),
            _ => anyhow::bail!("invalid part {part}, must be 1 or 2"),
        };
        println!("Runtime: {:.2?}", now.elapsed());
        answer
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Solution,
    Animation,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Kind::Solution => "solution",
            Kind::Animation => "animation",
        })
    }
}

pub struct Registration {
    pub kind: Kind,
    pub year: i32,
    pub day: u32,
    pub solve: fn(i32, String, String) -> anyhow::Result<String>,
}

inventory::collect!(Registration);

pub fn find(kind: Kind, year: i32, day: u32) -> Option<&'static Registration> {
    inventory::iter::<Registration>
        .into_iter()
        .find(|entry| entry.kind == kind && entry.year == year && entry.day == day)
}
