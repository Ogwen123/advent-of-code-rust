#[path = "../../utils.rs"]
mod aoc_utils;

use aoc_utils::lines;
use std::fs;

fn part1(data: String) {
    let lines = lines(data);
}

fn part2(data: String) {}

fn main() {
    let data: String = fs::read_to_string("./2026/6/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
