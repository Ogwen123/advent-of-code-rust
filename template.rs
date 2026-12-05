#[path = "../../utils.rs"]
mod aoc_utils;

use std::fs;

fn part1(data: String) {

}

fn part2(data: String) {

}

fn main() {
    let data: String = fs::read_to_string("./year/day/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
