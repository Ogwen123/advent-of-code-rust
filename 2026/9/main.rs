#[path = "../../utils.rs"]
mod aoc_utils;

use std::fs;
use crate::aoc_utils::Grid;

trait MainBoard {
    fn ensure_corners(&mut self);
}

impl MainBoard for Grid<char> {
    fn ensure_corners(&mut self) {
        self.set(0, 0, 'F');
        self.set(self.w - 1, 0, '7');
        self.set(0, self.h - 1, 'L');
        self.set(self.w - 1, self.h - 1, 'F');
    }
}

fn part1(data: String) {
    let mut mb: Grid<char> = Grid::from(data);

    mb.ensure_corners();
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
