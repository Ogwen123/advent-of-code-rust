#[path = "../../utils.rs"]
mod aoc_utils;

use aoc_utils::Grid;
use std::cmp::min;
use std::fs;

trait Squares {
    fn get_square(&self, x: usize, y: usize, size: usize) -> Option<(char, char, char, char)>;

    fn get_rotated_square(
        &self,
        x: usize,
        y: usize,
        size: usize,
        r: usize,
    ) -> Option<(char, char, char, char)>;
}

impl Squares for Grid<char> {
    fn get_square(&self, x: usize, y: usize, size: usize) -> Option<(char, char, char, char)> {
        if x + size > self.w || y + size > self.h {
            return None;
        }

        Some((
            self.content[self.w * y + x],
            self.content[self.w * y + x + size],
            self.content[self.w * (y + size) + x],
            self.content[self.w * (y + size) + x + size],
        ))
    }

    fn get_rotated_square(
        &self,
        x: usize,
        y: usize,
        size: usize,
        r: usize,
    ) -> Option<(char, char, char, char)> {
        Some((
            self.content[self.w * y + x + r],
            self.content[self.w * (y + r) + x + size],
            self.content[self.w * (y + size - r) + x],
            self.content[self.w * (y + size) + x + size - r],
        ))
    }
}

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
