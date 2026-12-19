#[path = "../../utils.rs"]
mod aoc_utils;

use crate::aoc_utils::Grid;
use std::fs;

const UP: u8 = 0b00000001;
const DOWN: u8 = 0b00000010;
const LEFT: u8 = 0b00000100;
const RIGHT: u8 = 0b00001000;

const UP_OB: u8 = 0b00010000;
const DOWN_OB: u8 = 0b00100000;
const LEFT_OB: u8 = 0b01000000;
const RIGHT_OB: u8 = 0b10000000;

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const VERTICAL: char = '|';
const HORIZONTAL: char = '-';
const BR: char = 'F'; // BR = Bottom and Right
const BL: char = '7';
const TR: char = 'L';
const TL: char = 'J';

macro_rules! allows {
    ($allowed:expr; $([$($flag:expr),+ $(,)?]),+ $(,)?) => {{
        let allowed = $allowed;
        false $(|| {
            let mask = 0 $(| $flag)+;
            allowed & mask == mask
        })+
    }};
}

trait MainBoard<T> {
    fn fetch_surroundings(&self, x: usize, y: usize) -> (char, char, char, char); // (Up, Right, Down, Left) <- clockwise
    fn possible_directions(&self, x: usize, y: usize) -> u8;
    fn get_cost(&self, x: usize, y: usize) -> usize;
    fn add_trace(&mut self, x: usize, y: usize, value: T, add: &mut usize);
}

impl MainBoard<char> for Grid<char> {
    fn fetch_surroundings(&self, x: usize, y: usize) -> (char, char, char, char) {
        let _x = x as isize;
        let _y = y as isize;
        let mut res = (OBSTRUCTION, OBSTRUCTION, OBSTRUCTION, OBSTRUCTION); // assume worst case where all are blocked
        if _y - 1 >= 0 {
            res.0 = self.get(x, y - 1)
        }
        if y + 1 < self.h {
            res.2 = self.get(x, y + 1)
        }
        if _x - 1 >= 0 {
            res.3 = self.get(x - 1, y)
        }
        if x + 1 < self.w {
            res.1 = self.get(x + 1, y)
        }

        res
    }

    fn possible_directions(&self, x: usize, y: usize) -> u8 {
        let mut directions: u8 = 0;

        let (up, right, down, left) = self.fetch_surroundings(x, y);

        if up != OBSTRUCTION && (up == BL || up == BR || up == VERTICAL) {
            directions += UP;
        } else if up != DAMAGED {
            directions += UP_OB;
        }

        if right != OBSTRUCTION && (right == BL || right == TL || right == HORIZONTAL) {
            directions += RIGHT;
        } else if right != DAMAGED {
            directions += RIGHT_OB;
        }

        if down != OBSTRUCTION && (down == TR || down == TL || down == VERTICAL) {
            directions += DOWN;
        } else if down != DAMAGED {
            directions += DOWN_OB;
        }

        if left != OBSTRUCTION && (left == TR || left == BR || left == HORIZONTAL) {
            directions += LEFT;
        } else if left != DAMAGED {
            directions += LEFT_OB;
        }

        directions
    }

    fn get_cost(&self, x: usize, y: usize) -> usize {
        let cost = match self.get(x, y) {
            VERTICAL => 2,
            HORIZONTAL => 3,
            BR => 5,
            BL => 7,
            TR => 11,
            TL => 13,
            _ => {
                return 0;
            }
        };

        (1 + y + (1000 * x)) * cost
    }

    fn add_trace(&mut self, x: usize, y: usize, value: char, add: &mut usize) {
        if self.get(x, y) != DAMAGED {
            return;
        }
        self.set(x, y, value);
        *add += 1;
    }
}

fn part1(data: String) {
    let mut mb: Grid<char> = Grid::from(data);

    let mut added = 4;

    mb.add_trace(0, 0, BR, &mut added);
    mb.add_trace(mb.w - 1, 0, BL, &mut added);
    mb.add_trace(0, mb.h - 1, TR, &mut added);
    mb.add_trace(mb.w - 1, mb.h - 1, TL, &mut added);

    while added > 0 {
        added = 0;
        for y in 0..mb.h {
            for x in 0..mb.w {
                let c = mb.get(x, y);
                if c != DAMAGED {
                    continue;
                }
                let allowed = mb.possible_directions(x, y);

                if allows!(allowed; [LEFT, RIGHT], [UP_OB, DOWN_OB]) {
                    mb.add_trace(x, y, HORIZONTAL, &mut added);
                } else if allows!(allowed; [UP, DOWN], [LEFT_OB, RIGHT_OB]) {
                    mb.add_trace(x, y, VERTICAL, &mut added);
                } else if allows!(allowed; [LEFT, DOWN], [RIGHT_OB, UP_OB]) {
                    mb.add_trace(x, y, BL, &mut added);
                } else if allows!(allowed; [LEFT, UP], [RIGHT_OB, DOWN_OB]) {
                    mb.add_trace(x, y, TL, &mut added);
                } else if allows!(allowed; [RIGHT, DOWN], [LEFT_OB, UP_OB]) {
                    mb.add_trace(x, y, BR, &mut added);
                } else if allows!(allowed; [RIGHT, UP], [LEFT_OB, DOWN_OB]) {
                    mb.add_trace(x, y, TR, &mut added);
                }
            }
        }
    }

    let mut res = 0;
    for y in 0..mb.h {
        for x in 0..mb.w {
            res += mb.get_cost(x, y);
        }
    }

    println!("{}", res);
}

fn part2(data: String) {}

fn main() {
    let data: String = fs::read_to_string("./2026/9/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
