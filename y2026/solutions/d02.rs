use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D02;

#[solution(2026, 2)]
impl Solve for D02 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let lookup = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
        let mut loops = 0;
        let mut idx = 0;
        for waypoint in input[0].chars() {
            let next_idx = lookup[&waypoint];
            if next_idx <= idx {
                loops += 1;
            }
            idx = next_idx;
        }

        return Ok((6 * loops + idx).to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut program: HashMap<char, i32> = HashMap::new();
        for waypoint in input[0].chars() {
            program.entry(waypoint).and_modify(|x| *x += 1).or_insert(1);
        }

        let lookup = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

        let waypoints = Waypoints {
            lookup: lookup,
            program: program,
            current: 'r',
        };

        let mut sum = 0;
        for (_, dist) in waypoints {
            sum += dist;
        }

        return Ok(sum.to_string());
    }
}

struct Waypoints {
    lookup: HashMap<char, i32>,
    program: HashMap<char, i32>,
    current: char,
}

impl Waypoints {
    pub fn dist(&self, a: char, b: char) -> i32 {
        if self.lookup[&b] == self.lookup[&a] {
            return 6;
        }
        if self.lookup[&b] < self.lookup[&a] {
            6 - (self.lookup[&a] - self.lookup[&b])
        } else {
            self.lookup[&b] - self.lookup[&a]
        }
    }
}

impl Iterator for Waypoints {
    type Item = (char, i32);

    fn next(&mut self) -> Option<Self::Item> {
        let mut furthest = 0;
        let mut furthest_waypoint = &' ';
        for (waypoint, count) in &self.program {
            if *count == 0 {
                continue;
            }
            let dist = self.dist(self.current, *waypoint);
            if dist >= furthest {
                furthest = dist;
                furthest_waypoint = waypoint;
            }
        }
        if furthest_waypoint == &' ' {
            return None;
        } else {
            self.current = *furthest_waypoint;
            self.program
                .entry(self.current)
                .and_modify(|x| *x -= 1)
                .or_insert(0);
            return Some((self.current, furthest));
        }
    }
}
