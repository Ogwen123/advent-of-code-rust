#[path = "../../utils.rs"]
mod aoc_utils;

use aoc_utils::lines;
use std::collections::HashMap;
use std::fs;

fn part1(data: String) {
    let mut hm: HashMap<i32, i32> = HashMap::new();

    for _i in lines(data) {
        let i = _i.parse::<i32>().expect(_i.as_str());
        hm.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut hm_vec: Vec<_> = hm.into_iter().collect();
    hm_vec.sort_by(|a, b| b.1.cmp(&a.1));

    println!("{}", hm_vec[0].0 * hm_vec[1].0 * hm_vec[2].0)
}

fn part2(data: String) {
    let mut hm: HashMap<i32, i32> = HashMap::new();

    for _i in lines(data) {
        let i = _i.parse::<i32>().expect(_i.as_str());
        hm.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut hm_vec: Vec<_> = hm.into_iter().collect();
    hm_vec.sort_by(|a, b| a.1.cmp(&b.1));

    println!("{}", hm_vec[0].0 * hm_vec[1].0 * hm_vec[2].0)
}

fn main() {
    let data: String = fs::read_to_string("./2026/1/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();
    part1(data.clone());
    part2(data);
}
