use std::collections::HashMap;

use anyhow::Result;
use utils::{
    animations::{self, Grid, Recorder},
    cycle_detection::{digest_map, CycleDetector},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d18::{get_neighbours, D18};

pub struct A18;

#[animation(2018, 18)]
impl Solve for A18 {
    fn part1(input: String, path: &str) -> Result<String> {
        let (mut map, mut rec, grid) = setup(path);
        rec.frame_delay(250.0);

        for i in 0..1000 {
            map = step(&map);
            draw(&mut rec, grid, &map, i);
        }

        animations::save(rec, "2018_day_18");
        D18::part1(input, path)
    }

    fn part2(input: String, path: &str) -> Result<String> {
        let (mut map, mut rec, grid) = setup(path);
        rec.frame_delay(150.0);

        let mut cycle_detector = CycleDetector::<u64, i32>::new();
        let mut i = 0;
        while !cycle_detector.cycle_detected {
            map = step(&map);
            draw(&mut rec, grid, &map, i);

            let forest = map.values().filter(|c| **c == '|').count() as i32;
            let lumberyard = map.values().filter(|c| **c == '#').count() as i32;
            cycle_detector.push(digest_map(&map), forest * lumberyard);
            i += 1;
        }

        animations::save(rec, "2018_day_18");
        D18::part2(input, path)
    }
}

fn setup(path: &str) -> (HashMap<(i32, i32), char>, Recorder, Grid) {
    let lines = file_reader::read_lines(path);
    let mut map: HashMap<(i32, i32), char> = HashMap::new();
    for (y, line) in lines.iter().enumerate() {
        for (x, char) in line.chars().enumerate() {
            map.insert((x as i32, y as i32), char);
        }
    }

    let mut rec = Recorder::new("2018 Day 18");
    let grid = rec.grid("area", lines[0].len(), lines.len());
    rec.state(grid, "trees", "#2e8b57")
        .state(grid, "lumberyard", "#8b5a2b");
    (map, rec, grid)
}

fn step(map: &HashMap<(i32, i32), char>) -> HashMap<(i32, i32), char> {
    let mut new_map: HashMap<(i32, i32), char> = HashMap::new();
    for ((x, y), c) in map {
        let (_, trees, yard) = get_neighbours(*x, *y, map);
        let next = match *c {
            '|' if yard >= 3 => '#',
            '#' if yard < 1 || trees < 1 => '.',
            '.' if trees >= 3 => '|',
            '|' | '#' | '.' => *c,
            _ => continue,
        };
        new_map.insert((*x, *y), next);
    }
    new_map
}

fn draw(rec: &mut Recorder, grid: Grid, map: &HashMap<(i32, i32), char>, step: usize) {
    rec.redraw(grid, |x, y| match map.get(&(x as i32, y as i32)) {
        Some('|') => "trees",
        Some('#') => "lumberyard",
        _ => "empty",
    });
    rec.frame(format!("Iteration: {}", step));
}
