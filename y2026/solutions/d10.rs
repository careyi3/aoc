use priority_queue::PriorityQueue;
use std::cmp::Reverse;
use std::collections::HashMap;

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
            for start in starts {
                djikstra(map, *start, targets);
            }
            let mut sum = 0;
            for target in targets {
                sum += map[target];
            }
            ans *= sum as i64;
        }

        return Ok(ans.to_string());
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        return Ok(input.first().unwrap().to_string());
    }
}

fn djikstra(map: &mut HashMap<(i32, i32), i32>, start: (i32, i32), targets: &Vec<(i32, i32)>) {
    let mut pq = seed_pq(&map, start);

    while let Some(((x, y), dist)) = pq.pop() {
        let dist_num = dist.0;
        map.insert((x, y), dist.0);
        if targets.contains(&(x, y)) {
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
) -> PriorityQueue<(i32, i32), Reverse<i32>> {
    let mut pq: PriorityQueue<(i32, i32), Reverse<i32>> = PriorityQueue::new();

    for (x, y) in map.keys() {
        if (*x, *y) == start {
            pq.push((*x, *y), Reverse(0));
        } else {
            pq.push((*x, *y), Reverse(1000000));
        }
    }

    return pq;
}
