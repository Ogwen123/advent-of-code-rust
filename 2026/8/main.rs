#[path = "../../utils.rs"]
mod aoc_utils;

use std::fs;
use std::ops::Index;

struct SeedData {
    seed: String,
    start: usize,
    length: usize,
}

const OFFSET: usize = 100_000_000_000_000;

/// Naive solution where you actually build the full string and extract the password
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

    fn sl(&self) -> usize {
        self.seed.len()
    }

    fn char(&self, pos: usize) -> String {
        self.seed.chars().nth(pos).unwrap().to_string()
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

// Formula I got from the quadratic formula and sum of a series for calculating the step a position was added in
// step = ceil(1/2(-1 + sqrt(1 + 8(pos - start length))))
/// Returns (step number, position in step)
fn get_step(pos: usize, start_len: usize) -> (usize, usize) {
    if pos < start_len {
        return (0, pos);
    }

    let step_num =
        ((-1_f64 + ((1 + 8 * (pos - start_len + 1)) as f64).sqrt()) / 2_f64).ceil() as usize;

    let step_start = start_len + (step_num * (step_num + 1)) / 2; // gives length after step_num steps (the end pos of the step)

    (step_num, pos - (step_start - step_num))
}

fn solve(sd: SeedData) -> String {
    let mut password: String = String::new();

    // 1 indexed to 0 indexed
    let pw_start = sd.start - 1 + OFFSET;
    let pw_end = sd.start + sd.length - 1 + OFFSET;

    for i in pw_start..pw_end {
        let mut source = i;

        while source >= sd.seed.len() {
            let (step, pos_in_step) = get_step(source, sd.sl());
            source = ((2 * step) - 2) - pos_in_step;
        }

        password += sd.char(source).as_str();
    }

    password
}

fn part1(data: String) {
    let sd = SeedData::new(data);

    println!("{}", sd.extend()[sd.start - 1..].to_string())
}

fn part2(data: String) {
    let sd = SeedData::new(data);

    println!("{}", solve(sd))
}

fn main() {
    let data: String = fs::read_to_string("./2026/8/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
