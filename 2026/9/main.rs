#[path = "../../utils.rs"]
mod aoc_utils;

use crate::aoc_utils::Grid;
use std::fs;

const UP: u8 = 0b00000001;
const DOWN: u8 = 0b00000010;
const LEFT: u8 = 0b00000100;
const RIGHT: u8 = 0b00001000;

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const VERTICAL: char = '|';
const HORIZONTAL: char = '-';
const BR: char = 'F';
const BL: char = '7';
const TR: char = 'L';
const TL: char = 'J';

trait MainBoard<T> {
    fn fetch_surroundings(&self, x: usize, y: usize) -> (char, char, char, char); // (Up, Right, Down, Left) <- clockwise
    fn possible_directions(&self, x: usize, y: usize) -> (u8, u8);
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
        
        if x == 0 && y == 0 {
            println!("{:?}", res)
        }
        
        res
    }

    fn possible_directions(&self, x: usize, y: usize) -> (u8, u8) {
        let mut allowed: u8 = 0;
    let mut obstructed: u8 = 0;
        
        let (up, right, down, left) = self.fetch_surroundings(x, y);

        if up != OBSTRUCTION && (up == BL || up == BR || up == VERTICAL) {
            allowed += UP;
        } else if up == OBSTRUCTION {
            obstructed += UP;
        }

        if right != OBSTRUCTION && (right == BL || right == TL || right == HORIZONTAL) {
            allowed += RIGHT;
        } else if right == OBSTRUCTION {
            obstructed += RIGHT;
        }

        if down != OBSTRUCTION && (down == TR || down == TL || down == VERTICAL) {
            allowed += DOWN;
        } else if down == OBSTRUCTION {
            obstructed += DOWN;
        }

        if left != OBSTRUCTION && (left == TR || left == BR || down == HORIZONTAL) {
            allowed += LEFT;
        } else if left == OBSTRUCTION {
            obstructed += LEFT;
        }

        (allowed, obstructed)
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

        1 + (y + 1000 * x) * cost
    }

    fn add_trace(&mut self, x: usize, y: usize, value: char, add: &mut usize) {
        self.set(x, y, value);
        *add += self.get_cost(x, y);
        println!("adding {} at {},{}", value, x, y);
    }
}

fn part1(data: String) {
    let mut mb: Grid<char> = Grid::from(data);

    let mut res: usize = 0;
    let mut old_res = 1;
    while old_res != res {
        println!("{}, {}", res, old_res);
        old_res = res;
        mb.print();
        for y in 0..mb.h {
            for x in 0..mb.w {
                let c = mb.get(x, y);
                if c != DAMAGED {
                    continue
                }

                let (allowed, obstructed) = mb.possible_directions(x, y);

                if allowed == LEFT + RIGHT || allowed == LEFT || allowed == RIGHT || obstructed == UP + DOWN {
                    mb.add_trace(x, y, HORIZONTAL, &mut res);
                }
                if allowed == UP + DOWN || allowed == DOWN || allowed == UP || obstructed == LEFT + RIGHT {
                    mb.add_trace(x, y, VERTICAL, &mut res);
                }
                if allowed == LEFT + DOWN || obstructed == RIGHT + UP {
                    mb.add_trace(x, y, BL, &mut res);
                }
                if allowed == LEFT + UP || obstructed == RIGHT + DOWN {
                    mb.add_trace(x, y, TL, &mut res);
                }
                if allowed == RIGHT + DOWN || obstructed == LEFT + UP {
                    mb.add_trace(x, y, BR, &mut res);
                }
                if allowed == RIGHT + UP || obstructed == LEFT + DOWN {
                    mb.add_trace(x, y, TR, &mut res);
                }
            }
        }
    }

    println!("{}", res);
}

fn part2(data: String) {}

fn main() {
    let data: String = fs::read_to_string("./2026/9/test.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
