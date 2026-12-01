use std::collections::HashMap;

use anyhow::Result;
use utils::{
    cycle_detection::{digest_map, CycleDetector},
    file_reader,
    harness::{solution, Solve},
};

pub struct D18;

const DIRS: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, -1),
    (-1, 1),
];

#[solution(2018, 18)]
impl Solve for D18 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashMap<(i32, i32), char> = HashMap::new();

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                map.insert((x as i32, y as i32), char);
            }
        }

        let mut i = 0;
        while i < 1000 {
            let mut new_map: HashMap<(i32, i32), char> = HashMap::new();

            for ((x, y), c) in &map {
                let (_, trees, yard) = get_neighbours(*x, *y, &map);

                match *c {
                    '|' => {
                        if yard >= 3 {
                            new_map.insert((*x, *y), '#');
                        } else {
                            new_map.insert((*x, *y), '|');
                        }
                    }
                    '#' => {
                        if yard >= 1 && trees >= 1 {
                            new_map.insert((*x, *y), '#');
                        } else {
                            new_map.insert((*x, *y), '.');
                        }
                    }
                    '.' => {
                        if trees >= 3 {
                            new_map.insert((*x, *y), '|');
                        } else {
                            new_map.insert((*x, *y), '.');
                        }
                    }
                    _ => {}
                }
            }

            map = new_map;
            i += 1;
        }

        let mut forest = 0;
        let mut lumberyard = 0;

        for (_, c) in map {
            match c {
                '|' => forest += 1,
                '#' => lumberyard += 1,
                _ => {}
            }
        }

        return Ok((forest * lumberyard).to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashMap<(i32, i32), char> = HashMap::new();

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                map.insert((x as i32, y as i32), char);
            }
        }

        let mut cycle_detector = CycleDetector::<u64, i32>::new();
        while !cycle_detector.cycle_detected {
            let mut new_map: HashMap<(i32, i32), char> = HashMap::new();

            for ((x, y), c) in &map {
                let (_, trees, yard) = get_neighbours(*x, *y, &map);

                match *c {
                    '|' => {
                        if yard >= 3 {
                            new_map.insert((*x, *y), '#');
                        } else {
                            new_map.insert((*x, *y), '|');
                        }
                    }
                    '#' => {
                        if yard >= 1 && trees >= 1 {
                            new_map.insert((*x, *y), '#');
                        } else {
                            new_map.insert((*x, *y), '.');
                        }
                    }
                    '.' => {
                        if trees >= 3 {
                            new_map.insert((*x, *y), '|');
                        } else {
                            new_map.insert((*x, *y), '.');
                        }
                    }
                    _ => {}
                }
            }

            map = new_map;

            let mut forest = 0;
            let mut lumberyard = 0;

            for c in map.values() {
                match c {
                    '|' => forest += 1,
                    '#' => lumberyard += 1,
                    _ => {}
                }
            }

            let val = forest * lumberyard;
            let digest = digest_map(&map);

            cycle_detector.push(digest, val);
        }

        return Ok(cycle_detector.get(1000000000).to_string());
    }
}

pub fn get_neighbours(x: i32, y: i32, map: &HashMap<(i32, i32), char>) -> (i32, i32, i32) {
    let mut open = 0;
    let mut trees = 0;
    let mut yard = 0;

    for (dx, dy) in DIRS {
        if let Some(x) = map.get(&(x + dx, y + dy)) { match *x {
            '|' => trees += 1,
            '#' => yard += 1,
            '.' => open += 1,
            _ => {}
        } }
    }

    return (open, trees, yard);
}
