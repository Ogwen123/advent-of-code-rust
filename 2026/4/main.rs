#[path = "../../utils.rs"]
mod aoc_utils;

use std::fs;
use crate::aoc_utils::lines;

fn repeat(seed: String, length: usize) ->  String{
    let mut output: String = seed.as_str().repeat((length / seed.len()) + 1);
    output.truncate(length);
    output
}

fn permutate(barcode: String) -> Vec<String> {
    let output: Vec<String> = Vec::new();
    let fillers = barcode.chars().filter(|x| x != &'?').un


    output
}

fn part1(data: String) {
    for barcode in lines(data) {
        for i in 0..barcode.len() {
            if repeat()
        }
    }
}

fn part2(data: String) {

}

fn main() {
    let data: String = fs::read_to_string("./2026/4/test.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
