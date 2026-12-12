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

impl SeedData {
    fn new(data: String) -> Self {
        let lines = data
            .split("\r\n")
            .map(|x| x.to_string())
            .collect::<Vec<String>>();

        Self {
            seed: lines[0].split_once(": ").unwrap().1.to_string(),
            start: lines[1]
                .chars()
                .filter(|x| x.is_numeric())
                .collect::<String>()
                .parse::<usize>()
                .unwrap(),
            length: lines[2]
                .chars()
                .filter(|x| x.is_numeric())
                .collect::<String>()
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
}

// Formula I got from the quadratic formula and sum of a series for calculating the step a position was added in
// step = ceil(1/2(-1 + sqrt(1 + 8(pos - start length))))
/// Returns (step number, position in step)
fn update_pos(pos: &mut usize, start_len: usize) {
    if *pos < start_len {
        return;
    }

    let step =
        ((-1_f64 + ((1 + 8 * (*pos - start_len + 1)) as f64).sqrt()) / 2_f64).ceil() as usize;

    let step_start = start_len + (step * (step + 1)) / 2; // gives length after step_num steps (the end pos of the step)

    let pos_in_step = *pos - (step_start - step);

    *pos = ((2 * step) - 2) - pos_in_step;
}

fn solve(sd: SeedData) -> String {
    let mut password: String = String::new();
    // 1 indexed to 0 indexed
    let pw_start = sd.start - 1;
    let pw_end = sd.start + sd.length - 1;

    for i in pw_start..pw_end {
        let mut source = i;
        while source >= sd.seed.len() {
            update_pos(&mut source, sd.sl());
        }
        password += sd.char(source).as_str();
    }

    password
}

fn part1(data: String) {
    let sd = SeedData::new(data);

    println!("{}", solve(sd))
}

fn part2(data: String) {
    let mut sd = SeedData::new(data);
    sd.start += OFFSET;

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
