use std::collections::HashMap;

use anyhow::Result;
use utils::{
    animations::{self, Recorder},
    file_reader,
    harness::{animation, Solve},
};

use crate::solutions::d01::D01;

const BOARD_SIZE: usize = 10;

pub struct A01;

#[animation(2026, 1)]
impl Solve for A01 {
    fn part1(input: String, path: &str) -> Result<String> {
        record(path, Rank::Most)?;
        D01::part1(input, path)
    }

    fn part2(input: String, path: &str) -> Result<String> {
        record(path, Rank::Least)?;
        D01::part2(input, path)
    }
}

#[derive(Clone, Copy)]
enum Rank {
    Most,
    Least,
}

impl Rank {
    fn part(self) -> u8 {
        match self {
            Rank::Most => 1,
            Rank::Least => 2,
        }
    }

    fn state(self) -> &'static str {
        match self {
            Rank::Most => "most",
            Rank::Least => "least",
        }
    }

    fn leaders(self, inventory: &HashMap<i32, i32>, size: usize) -> Vec<(i32, i32)> {
        let mut entries: Vec<(i32, i32)> = inventory
            .iter()
            .map(|(id, count)| (*id, *count))
            .collect();
        match self {
            Rank::Most => entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))),
            Rank::Least => entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
        }
        entries.truncate(size);
        entries
    }
}

fn record(path: &str, rank: Rank) -> Result<()> {
    let ids = file_reader::read_lines(path)
        .iter()
        .map(|id| id.parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;

    let mut distinct = ids.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let index: HashMap<i32, usize> = distinct.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let board_size = distinct.len().min(BOARD_SIZE);

    let mut rec = Recorder::new(format!("2026 Day 1 Part {}", rank.part()));
    rec.frame_delay(20.0);
    let bars = rec.array("ids", distinct.iter().map(|_| 0));
    let board = rec.array(
        format!("{} common", rank.state()),
        (0..board_size).map(|_| 0),
    );
    for panel in [bars, board] {
        rec.state(panel, "scanned", "#7c83fd")
            .state(panel, "scanning", "#ffd60a")
            .state(panel, "most", "#00e5ff")
            .state(panel, "least", "#ff3df2");
    }

    let mut inventory: HashMap<i32, i32> = HashMap::new();
    let mut current = None;
    for (scanned, id) in ids.iter().enumerate() {
        let count = *inventory.entry(*id).and_modify(|f| *f += 1).or_insert(1);
        let at = index[id];
        if let Some(previous) = current.replace(at) {
            rec.set(bars, previous, "scanned");
        }
        rec.value(bars, at, count);
        rec.set(bars, at, "scanning");

        for (slot, (leader, n)) in rank.leaders(&inventory, board_size).into_iter().enumerate() {
            rec.value(board, slot, n);
            rec.label(board, slot, leader);
            let state = if leader == *id { "scanning" } else { "scanned" };
            rec.set(board, slot, state);
        }

        rec.var("scanned", scanned + 1);
        rec.frame(format!("Scanned {id}"));
    }

    if let Some(previous) = current {
        rec.set(bars, previous, "scanned");
    }
    let leaders = rank.leaders(&inventory, board_size);
    let picks = &leaders[..leaders.len().min(3)];
    for (slot, (id, count)) in picks.iter().enumerate() {
        rec.set(board, slot, rank.state());
        rec.set(bars, index[id], rank.state());
        rec.label(bars, index[id], format!("{id} ×{count}"));
    }
    let answer: i32 = picks.iter().map(|(id, _)| id).product();
    rec.var("answer", answer);
    let names: Vec<String> = picks.iter().map(|(id, _)| id.to_string()).collect();
    rec.frame(format!("{} common: {}", rank.state(), names.join(" × ")));

    animations::save(rec, &format!("2026_day_1_part_{}", rank.part()));
    Ok(())
}
