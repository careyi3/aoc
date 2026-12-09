use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D09;

const DIRS: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

const SHAPES: [[bool; 4]; 6] = [
    [true, false, false, true],
    [true, true, false, false],
    [false, false, true, true],
    [false, true, true, false],
    [true, false, true, false],
    [false, true, false, true],
];

#[solution(2026, 9)]
impl Solve for D09 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let mut map: HashMap<(i32, i32), [bool; 4]> = HashMap::new();
        let mut undefined: Vec<(i32, i32)> = vec![];

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                let mask: [bool; 4] = match char {
                    '.' => [true, true, true, true],
                    '#' => [false, false, false, false],
                    '7' => [true, false, false, true],
                    'J' => [true, true, false, false],
                    'F' => [false, false, true, true],
                    'L' => [false, true, true, false],
                    '|' => [false, true, false, true],
                    '-' => [true, false, true, false],
                    _ => [false, false, false, false],
                };
                if mask == [true, true, true, true] {
                    undefined.push((x as i32, y as i32));
                }
                map.insert((x as i32, y as i32), mask);
            }
        }

        let lookup = HashMap::from([
            ([true, false, false, true], 7),
            ([true, true, false, false], 13),
            ([false, false, true, true], 5),
            ([false, true, true, false], 11),
            ([true, false, true, false], 3),
            ([false, true, false, true], 2),
            ([false, false, false, false], 0),
            ([true, true, true, true], 0),
        ]);

        let mut new_undefined: Vec<(i32, i32)> = vec![];
        let mut previous_length = undefined.len();
        while new_undefined.len() != previous_length {
            new_undefined = vec![];
            for (x, y) in &undefined {
                let mut mask = [false, false, false, false];
                let mut must = [false, false, false, false];
                for (i, (dx, dy)) in DIRS.iter().enumerate() {
                    let bit: bool = if map.contains_key(&(*x + dx, *y + dy)) {
                        map[&(*x + dx, *y + dy)][(i + 2) % 4]
                    } else {
                        false
                    };
                    mask[i] = bit;
                    if bit && map[&(*x + dx, *y + dy)] != [true, true, true, true] {
                        must[i] = true;
                    }
                }
                let mut candidates = vec![];
                'outer: for (candidate, cost) in &lookup {
                    if *cost == 0 {
                        continue;
                    }
                    for (i, bit) in candidate.iter().enumerate() {
                        if *bit == false {
                            if must[i] {
                                continue 'outer;
                            }
                            continue;
                        } else {
                            if *bit != mask[i] {
                                continue 'outer;
                            }
                        }
                    }
                    candidates.push(candidate);
                }

                if candidates.len() == 1 {
                    map.insert((*x, *y), *candidates.pop().unwrap());
                } else {
                    new_undefined.push((*x, *y));
                }
            }
            previous_length = undefined.len();
            undefined = new_undefined.clone();
        }

        let mut time: i64 = 0;
        for ((x, y), mask) in map {
            let base = lookup[&mask];
            let total = base * (1 + y + (x * 1000)) as i64;
            time += total;
        }

        return Ok(time.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);
        let mut map: HashMap<(i32, i32), [bool; 4]> = HashMap::new();
        let mut undefined: Vec<(i32, i32)> = vec![];

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                let mask: [bool; 4] = match char {
                    '.' => [true, true, true, true],
                    '#' => [false, false, false, false],
                    '7' => [true, false, false, true],
                    'J' => [true, true, false, false],
                    'F' => [false, false, true, true],
                    'L' => [false, true, true, false],
                    '|' => [false, true, false, true],
                    '-' => [true, false, true, false],
                    _ => [false, false, false, false],
                };
                if mask == [true, true, true, true] {
                    undefined.push((x as i32, y as i32));
                }
                map.insert((x as i32, y as i32), mask);
            }
        }

        let lookup = HashMap::from([
            ([true, false, false, true], 7),
            ([true, true, false, false], 13),
            ([false, false, true, true], 5),
            ([false, true, true, false], 11),
            ([true, false, true, false], 3),
            ([false, true, false, true], 2),
            ([false, false, false, false], 0),
            ([true, true, true, true], 0),
        ]);

        let mut new_undefined: Vec<(i32, i32)> = vec![];
        let mut previous_length = undefined.len();
        while new_undefined.len() != previous_length {
            new_undefined = vec![];
            for (x, y) in &undefined {
                let mut mask = [false, false, false, false];
                let mut must = [false, false, false, false];
                for (i, (dx, dy)) in DIRS.iter().enumerate() {
                    let bit: bool = if map.contains_key(&(*x + dx, *y + dy)) {
                        map[&(*x + dx, *y + dy)][(i + 2) % 4]
                    } else {
                        false
                    };
                    mask[i] = bit;
                    if bit && map[&(*x + dx, *y + dy)] != [true, true, true, true] {
                        must[i] = true;
                    }
                }
                let mut candidates = vec![];
                'outer: for (candidate, cost) in &lookup {
                    if *cost == 0 {
                        continue;
                    }
                    for (i, bit) in candidate.iter().enumerate() {
                        if *bit == false {
                            if must[i] {
                                continue 'outer;
                            }
                            continue;
                        } else {
                            if *bit != mask[i] {
                                continue 'outer;
                            }
                        }
                    }
                    candidates.push(candidate);
                }

                if candidates.len() == 1 {
                    map.insert((*x, *y), *candidates.pop().unwrap());
                } else {
                    new_undefined.push((*x, *y));
                }
            }
            previous_length = undefined.len();
            undefined = new_undefined.clone();
        }

        let total = map
            .values()
            .filter(|mask| **mask != [false, false, false, false])
            .count();
        let size = (input[0].len() as i32, input.len() as i32);
        walk(&mut map, (0, 0), size, total);

        let mut time: i64 = 0;
        for ((x, y), mask) in map {
            let base = lookup[&mask];
            let total = base * (1 + y + (x * 1000)) as i64;
            time += total;
        }

        return Ok(time.to_string());
    }
}

fn walk(
    map: &mut HashMap<(i32, i32), [bool; 4]>,
    coord: (i32, i32),
    size: (i32, i32),
    total: usize,
) -> bool {
    let (width, height) = size;
    let (mut x, mut y) = coord;
    loop {
        if y == height {
            let start = *map
                .iter()
                .find(|(_, mask)| **mask != [false, false, false, false])
                .unwrap()
                .0;
            return loop_length(map, start, total) == Some(total);
        }
        if map[&(x, y)] == [true, true, true, true] {
            break;
        }
        x += 1;
        if x == width {
            x = 0;
            y += 1;
        }
    }

    let next = if x + 1 == width {
        (0, y + 1)
    } else {
        (x + 1, y)
    };
    for shape in SHAPES {
        if !fits(map, (x, y), shape) {
            continue;
        }
        map.insert((x, y), shape);
        let closed_too_early = match loop_length(map, (x, y), total) {
            Some(length) => length < total,
            None => false,
        };
        if !closed_too_early && walk(map, next, size, total) {
            return true;
        }
    }
    map.insert((x, y), [true, true, true, true]);
    false
}

fn fits(map: &HashMap<(i32, i32), [bool; 4]>, coord: (i32, i32), shape: [bool; 4]) -> bool {
    let (x, y) = coord;
    for (i, (dx, dy)) in DIRS.iter().enumerate() {
        let neighbour = match map.get(&(x + dx, y + dy)) {
            Some(mask) => *mask,
            None => [false, false, false, false],
        };
        if neighbour == [true, true, true, true] {
            continue;
        }
        if shape[i] != neighbour[(i + 2) % 4] {
            return false;
        }
    }
    true
}

fn loop_length(
    map: &HashMap<(i32, i32), [bool; 4]>,
    start: (i32, i32),
    total: usize,
) -> Option<usize> {
    let mut current = start;
    let mut came_from = 4;
    let mut length = 0;
    loop {
        let mask = *map.get(&current)?;
        if mask == [true, true, true, true] {
            return None;
        }
        let dir = (0..4).find(|&i| mask[i] && i != came_from)?;
        let (dx, dy) = DIRS[dir];
        current = (current.0 + dx, current.1 + dy);
        came_from = (dir + 2) % 4;
        length += 1;
        if current == start {
            return Some(length);
        }
        if length > total {
            return None;
        }
    }
}
