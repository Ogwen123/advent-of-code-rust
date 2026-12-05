#[path = "../../utils.rs"]
mod aoc_utils;

use aoc_utils::Grid;
use std::cmp::min;
use std::fs;

fn part1(data: String) {
    let grid = Grid::from(data);

    let mut count = 0;

    for y in 0..grid.h() {
        for x in 0..grid.w() {
            for size in 1..min(grid.w() - x, grid.h() - y) {
                let sq = grid.get_square(x, y, size).expect("grid returned nothing");
                if sq.0 == '#' && sq.1 == '#' && sq.2 == '#' && sq.3 == '#' {
                    count += 1;
                }
            }
        }
    }

    println!("{}", count);
}

fn part2(data: String) {
    let grid = Grid::from(data);

    let mut count = 0;

    for y in 0..grid.h() {
        for x in 0..grid.w() {
            for size in 1..min(grid.w() - x, grid.h() - y) {
                for rotation in 0..size {
                    let sq = grid
                        .get_rotated_square(x, y, size, rotation)
                        .expect("grid returned nothing");
                    if sq.0 == '#' && sq.1 == '#' && sq.2 == '#' && sq.3 == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{}", count);
}

fn main() {
    let data: String = fs::read_to_string("./2026/3/test.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
