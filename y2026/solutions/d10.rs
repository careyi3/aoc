use priority_queue::PriorityQueue;
use std::cmp::Reverse;
use std::collections::{HashMap, VecDeque};

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D10;

#[solution(2026, 10)]
impl Solve for D10 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut maps: Vec<(HashMap<(i32, i32), i32>, Vec<(i32, i32)>, Vec<(i32, i32)>)> = vec![];

        let mut x;
        let mut y = 0;
        let mut map = HashMap::new();
        let mut starts: Vec<(i32, i32)> = vec![];
        let mut targets: Vec<(i32, i32)> = vec![];
        for line in input {
            if line == "" {
                y = 0;
                maps.push((map, starts, targets));
                map = HashMap::new();
                starts = vec![];
                targets = vec![];
                continue;
            } else {
                x = 0;
                for char in line.chars() {
                    if char == '.' {
                        map.insert((x, y), 1000000);
                    }
                    if char == '@' {
                        starts.push((x, y));
                        map.insert((x, y), 0);
                    }
                    if char == 'S' {
                        targets.push((x, y));
                        map.insert((x, y), 1000000);
                    }
                    x += 1;
                }
            }
            y += 1;
        }
        maps.push((map, starts, targets));

        let mut ans: i64 = 1;
        for (map, starts, targets) in maps.iter_mut() {
            let mut sum = 0;
            for i in 0..targets.len() {
                let start = starts[i];
                let target = targets[i];
                djikstra(map, start, target);
                sum += map[&target];
            }
            ans *= sum as i64;
        }

        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let mut maps: Vec<(HashMap<(i32, i32), i32>, Vec<(i32, i32)>, Vec<(i32, i32)>)> = vec![];

        let mut x;
        let mut y = 0;
        let mut map = HashMap::new();
        let mut starts: Vec<(i32, i32)> = vec![];
        let mut targets: Vec<(i32, i32)> = vec![];
        for line in input {
            if line == "" {
                y = 0;
                maps.push((map, starts, targets));
                map = HashMap::new();
                starts = vec![];
                targets = vec![];
                continue;
            } else {
                x = 0;
                for char in line.chars() {
                    if char == '.' {
                        map.insert((x, y), 1000000);
                    }
                    if char == '@' {
                        starts.push((x, y));
                        map.insert((x, y), 0);
                    }
                    if char == 'S' {
                        targets.push((x, y));
                        map.insert((x, y), 1000000);
                    }
                    x += 1;
                }
            }
            y += 1;
        }
        maps.push((map, starts, targets));

        let mut ans: i64 = 1;
        for (map, starts, targets) in maps.iter_mut() {
            let start = starts
                .iter()
                .map(|(x, y)| format!("{},{}", x, y))
                .collect::<Vec<String>>()
                .join(":");
            let target = targets
                .iter()
                .map(|(x, y)| format!("{},{}", x, y))
                .collect::<Vec<String>>()
                .join(":");
            let hyper_map = hyper_a_star(map, start, target.clone());
            ans *= hyper_map[&target] as i64;
        }

        return Ok(ans.to_string());
    }
}

fn djikstra(map: &mut HashMap<(i32, i32), i32>, start: (i32, i32), target: (i32, i32)) {
    let mut pq = seed_pq(&map, start, target);

    while let Some(((x, y), dist)) = pq.pop() {
        let dist_num = dist.0;
        map.insert((x, y), dist.0);
        if (x, y) == target {
            break;
        }
        for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let next_x = x + dir[0];
            let next_y = y + dir[1];
            let item = pq.get(&(next_x, next_y));
            if let Some(item) = item {
                if dist_num + 1 < item.1 .0 {
                    pq.change_priority(&(next_x, next_y), Reverse(dist_num + 1));
                }
            }
        }
    }
}

fn seed_pq(
    map: &HashMap<(i32, i32), i32>,
    start: (i32, i32),
    target: (i32, i32),
) -> PriorityQueue<(i32, i32), Reverse<i32>> {
    let mut pq: PriorityQueue<(i32, i32), Reverse<i32>> = PriorityQueue::new();

    for x in start.0..=target.0 {
        for y in start.1..=target.1 {
            if !map.contains_key(&(x, y)) {
                continue;
            }
            if (x, y) == start {
                pq.push((x, y), Reverse(0));
            } else {
                pq.push((x, y), Reverse(1000000));
            }
        }
    }

    return pq;
}

fn hyper_a_star(
    map: &HashMap<(i32, i32), i32>,
    start: String,
    target: String,
) -> HashMap<String, i32> {
    let distances = shelter_distances(map, &target);
    let mut hyper_map: HashMap<String, i32> = HashMap::new();
    let mut pq: PriorityQueue<String, Reverse<i32>> = PriorityQueue::new();
    hyper_map.insert(start.clone(), 0);
    let start_estimate = estimate(&distances, &start);
    pq.push(start, Reverse(start_estimate));

    while let Some((state, _)) = pq.pop() {
        let dist_num = hyper_map[&state];
        if state == target {
            break;
        }
        for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let next = state
                .split(":")
                .map(|coord| {
                    let (x, y) = coord.split_once(",").unwrap();
                    let next_x = x.parse::<i32>().unwrap() + dir[0];
                    let next_y = y.parse::<i32>().unwrap() + dir[1];
                    if map.contains_key(&(next_x, next_y)) {
                        format!("{},{}", next_x, next_y)
                    } else {
                        coord.to_string()
                    }
                })
                .collect::<Vec<String>>()
                .join(":");
            let best = match hyper_map.get(&next) {
                Some(best) => *best,
                None => i32::MAX,
            };
            if dist_num + 1 < best {
                hyper_map.insert(next.clone(), dist_num + 1);
                let priority = dist_num + 1 + estimate(&distances, &next);
                pq.push(next, Reverse(priority));
            }
        }
    }
    return hyper_map;
}

fn shelter_distances(map: &HashMap<(i32, i32), i32>, target: &str) -> HashMap<(i32, i32), i32> {
    let mut distances: HashMap<(i32, i32), i32> = HashMap::new();
    let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
    for coord in target.split(":") {
        let (x, y) = coord.split_once(",").unwrap();
        let shelter = (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap());
        distances.insert(shelter, 0);
        queue.push_back(shelter);
    }

    while let Some((x, y)) = queue.pop_front() {
        let dist = distances[&(x, y)];
        for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let next = (x + dir[0], y + dir[1]);
            if map.contains_key(&next) && !distances.contains_key(&next) {
                distances.insert(next, dist + 1);
                queue.push_back(next);
            }
        }
    }
    return distances;
}

fn estimate(distances: &HashMap<(i32, i32), i32>, state: &str) -> i32 {
    state
        .split(":")
        .map(|coord| {
            let (x, y) = coord.split_once(",").unwrap();
            distances[&(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())]
        })
        .max()
        .unwrap()
}
