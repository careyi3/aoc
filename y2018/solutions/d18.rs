use std::collections::HashMap;

use anyhow::Result;
use utils::{
    annimations::{save_annimation_data, Frame},
    cycle_detection::{digest_map, CycleDetector},
    file_reader,
    harness::SolveResult,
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

impl SolveResult for D18 {
    fn part1(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashMap<(i32, i32), char> = HashMap::new();

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                map.insert((x as i32, y as i32), char);
            }
        }

        let mut frames: Vec<Frame> = vec![];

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
            let frame = generate_frame(&map, 50, 50, i);
            frames.push(frame);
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

        save_annimation_data(
            "2018_day_18".to_string(),
            50 as usize,
            50 as usize,
            frames,
            250.0,
        );

        return Ok((forest * lumberyard).to_string());
    }

    fn part2(_input: String, path: &String) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut map: HashMap<(i32, i32), char> = HashMap::new();

        for (y, line) in input.iter().enumerate() {
            for (x, char) in line.chars().enumerate() {
                map.insert((x as i32, y as i32), char);
            }
        }

        let mut frames: Vec<Frame> = vec![];

        let mut cycle_detector = CycleDetector::<u64, i32>::new();
        let mut i = 0;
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
            let frame = generate_frame(&map, 50, 50, i);
            frames.push(frame);

            let mut forest = 0;
            let mut lumberyard = 0;

            for (_, c) in &map {
                match c {
                    '|' => forest += 1,
                    '#' => lumberyard += 1,
                    _ => {}
                }
            }

            let val = forest * lumberyard;
            let digest = digest_map(&map);

            cycle_detector.push(digest, val);
            i += 1;
        }

        save_annimation_data(
            "2018_day_18".to_string(),
            50 as usize,
            50 as usize,
            frames,
            150.0,
        );
        return Ok(cycle_detector.get(1000000000).to_string());
    }
}

fn get_neighbours(x: i32, y: i32, map: &HashMap<(i32, i32), char>) -> (i32, i32, i32) {
    let mut open = 0;
    let mut trees = 0;
    let mut yard = 0;

    for (dx, dy) in DIRS {
        match map.get(&(x + dx, y + dy)) {
            Some(x) => match *x {
                '|' => trees += 1,
                '#' => yard += 1,
                '.' => open += 1,
                _ => {}
            },
            None => {}
        }
    }

    return (open, trees, yard);
}

fn generate_frame(map: &HashMap<(i32, i32), char>, width: i32, height: i32, step: usize) -> Frame {
    let mut grid: Vec<Vec<u8>> = vec![];
    for y in 0..height {
        let mut line = vec![];
        for x in 0..width {
            match map.get(&(x, y)) {
                Some(c) => match *c {
                    '|' => line.push(4),
                    '#' => line.push(1),
                    '.' => line.push(0),
                    _ => {}
                },
                None => {}
            }
        }
        grid.push(line);
    }
    return Frame {
        step,
        message: format!("Iteration: {}", step),
        grid,
        highlighted: vec![],
    };
}
