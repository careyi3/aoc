use std::collections::HashMap;

use anyhow::Result;
use utils::{
    file_reader,
    harness::{solution, Solve},
};

pub struct D07;

#[derive(Clone)]
enum RelationKind {
    At,
    Between,
    From,
}

#[derive(Clone)]
struct Relation {
    kind: RelationKind,
    targets: Vec<String>,
    coords: Option<(i32, i32)>,
}

#[solution(2026, 7)]
impl Solve for D07 {
    fn part1(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let (map, mut cache) = parse(input);
        let (x, y) = walk(&map, &mut cache, "SHOVEL".to_string()).unwrap();

        return Ok(format!("{},{}", x, y));
    }

    fn part2(_input: String, path: &str) -> Result<String> {
        let input = file_reader::read_lines(path);

        let (map, mut cache) = parse(input);

        while !cache["X"].is_some() {
            for key in cache.clone().keys() {
                if cache[key].is_some() {
                    continue;
                }
                walk(&map, &mut cache, key.to_string());
            }
            let mut count = 0;
            for key in cache.clone().keys() {
                if !cache[key].is_some() {
                    count += 1;
                    //print!("{} ", key);
                }
            }
            println!("{}", count);
        }

        let (x, y) = cache["X"].unwrap();

        return Ok(format!("{},{}", x, y));
    }
}

fn parse(
    input: Vec<String>,
) -> (
    HashMap<String, Relation>,
    HashMap<String, Option<(i32, i32)>>,
) {
    let mut map: HashMap<String, Relation> = HashMap::new();
    let mut cache: HashMap<String, Option<(i32, i32)>> = HashMap::new();

    for line in input {
        let tokens: Vec<_> = line.split(" ").collect();
        let id = tokens[0].to_string();
        cache.insert(id.clone(), None);
        if tokens[2] == "between" {
            map.insert(
                id.clone(),
                Relation {
                    kind: RelationKind::Between,
                    targets: vec![tokens[3].to_string(), tokens[5].to_string()],
                    coords: None,
                },
            );
            cache.insert(tokens[3].to_string(), None);
            cache.insert(tokens[5].to_string(), None);
        }
        if tokens[2] == "at" {
            let coords: Vec<i32> = tokens[3]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            map.insert(
                id.clone(),
                Relation {
                    kind: RelationKind::At,
                    targets: vec![],
                    coords: Some((coords[0], coords[1])),
                },
            );
            cache.insert(id.clone(), Some((coords[0], coords[1])));
        }
        if tokens[3] == "from" {
            let coords: Vec<i32> = tokens[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            map.insert(
                id.clone(),
                Relation {
                    kind: RelationKind::From,
                    targets: vec![tokens[4].to_string()],
                    coords: Some((coords[0], coords[1])),
                },
            );
            cache.insert(tokens[4].to_string(), None);
        }
    }
    (map, cache)
}

fn walk(
    map: &HashMap<String, Relation>,
    cache: &mut HashMap<String, Option<(i32, i32)>>,
    node: String,
) -> Option<(i32, i32)> {
    if cache.contains_key(&node) && cache[&node].is_some() {
        return cache[&node];
    }
    if !map.contains_key(&node) {
        return None;
    }
    let relation = &map[&node];
    match relation.kind {
        RelationKind::At => {
            let coords = relation.coords.unwrap();
            cache.insert(node, Some(coords));
            return Some(coords);
        }
        RelationKind::From => {
            let (dx, dy) = relation.coords.unwrap();
            match walk(map, cache, relation.targets[0].clone()) {
                Some((x, y)) => {
                    let coords = (x + dx, y + dy);
                    cache.insert(node, Some(coords));
                    return Some(coords);
                }
                None => {
                    return None;
                }
            }
        }
        RelationKind::Between => {
            let (x1, y1);
            match walk(map, cache, relation.targets[0].clone()) {
                Some((x, y)) => (x1, y1) = (x, y),
                None => {
                    return None;
                }
            };
            let (x2, y2);
            match walk(map, cache, relation.targets[1].clone()) {
                Some((x, y)) => (x2, y2) = (x, y),
                None => {
                    return None;
                }
            };

            let x = x1 - ((x1 - x2) / 2);
            let y = y1 - ((y1 - y2) / 2);

            cache.insert(node, Some((x, y)));

            return Some((x, y));
        }
    }
}
