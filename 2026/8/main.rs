#[path = "../../utils.rs"]
mod aoc_utils;

use std::fs;

struct SeedData {
    seed: String,
    start: usize,
    length: usize,
}

impl SeedData {
    fn new(data: String) -> Self {
        let lines = data
            .split("\r\n")
            .map(|x| x.to_string())
            .collect::<Vec<String>>();

        Self {
            seed: lines[0].split_once(": ").unwrap().1.to_string(),
            start: lines[1]
                .split_once(": ")
                .unwrap()
                .1
                .parse::<usize>()
                .unwrap(),
            length: lines[2]
                .split_once(": ")
                .unwrap()
                .1
                .parse::<usize>()
                .unwrap(),
        }
    }

    fn extend(&self) -> String {
        let mut string: String = self.seed.clone();
        let mut count = 0;
        let len = self.start + self.length;

        while string.len() < len {
            string += &string.clone()[count..count * 2 + 1]
                .chars()
                .rev()
                .collect::<String>()
                .as_str();
            count += 1;
        }

        string.truncate(len - 1);
        string
    }
}

fn part1(data: String) {
    let sd = SeedData::new(data);

    println!("{}", sd.extend()[sd.start - 1..].to_string())
}

fn part2(data: String) {}

fn main() {
    let data: String = fs::read_to_string("./2026/8/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
