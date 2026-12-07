#[path = "../../utils.rs"]
mod aoc_utils;

use std::collections::HashSet;
use std::fs;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Part {
    Num(u32),
    Mult(u32),
    Div(u32),
    Rep(u32, u32),
    Oct,
    Back,
}

impl Part {
    fn new(str: String) -> Self {
        if str == "[oct]" {
            Part::Oct
        } else if str == "[bksp]" {
            Part::Back
        } else if str.contains("->") {
            let trimmed = str.replace('[', "").replace(']', "");
            let mut nums = trimmed.split("->");
            Part::Rep(
                nums.next().unwrap().parse::<u32>().unwrap(),
                nums.next().unwrap().parse::<u32>().unwrap(),
            )
        } else if str.starts_with("[/") {
            Part::Div(
                str.replace("[/", "")
                    .replace(']', "")
                    .parse::<u32>()
                    .unwrap(),
            )
        } else if str.starts_with("[*") {
            Part::Mult(
                str.replace("[*", "")
                    .replace(']', "")
                    .parse::<u32>()
                    .unwrap(),
            )
        } else {
            Part::Num(
                str.replace("[", "")
                    .replace(']', "")
                    .parse::<u32>()
                    .unwrap(),
            )
        }
    }

    fn apply(&self, curr: u32) -> u32 {
        match self {
            Part::Num(x) => curr * 10 + x,
            Part::Mult(x) => curr * x,
            Part::Div(x) => curr / x,
            Part::Rep(x, y) => curr
                .to_string()
                .replace(x.to_string().as_str(), y.to_string().as_str())
                .parse::<u32>()
                .unwrap(),
            Part::Oct => {
                let init_power = (curr as f64).sqrt().sqrt().floor() as u32;

                let mut track = curr.clone();
                let mut oct = String::new();

                for i in 0..init_power + 1 {
                    let p = init_power - i;
                    let mut current_power = 0;
                    while track >= 8_u32.pow(p) {
                        track -= 8_u32.pow(p);
                        current_power += 1;
                    }

                    oct += current_power.to_string().as_str();
                }

                oct.parse::<u32>().expect(
                    format!(
                        "turning {} in oct got {}, init power was {}",
                        curr, oct, init_power
                    )
                    .as_str(),
                )
            }
            Part::Back => curr / 10,
        }
    }
}

fn get_next_permutation_layer(input: Vec<Vec<Part>>, parts: Vec<Part>) -> Vec<Vec<Part>> {
    input
        .iter()
        .map(|x| {
            parts
                .clone()
                .into_iter()
                .map(move |y| {
                    let mut temp = x.clone();
                    temp.push(y);
                    temp
                })
                .collect::<Vec<Vec<Part>>>()
        })
        .flatten()
        .collect::<Vec<Vec<Part>>>()
}

fn calculate_parts(parts: Vec<Part>) -> u32 {
    let mut num: u32 = 0;

    for i in parts {
        num = i.apply(num);
    }

    num
}

fn part1(data: String) {
    let parts = data
        .split(' ')
        .map(|x| Part::new(x.to_string()))
        .collect::<Vec<Part>>();

    let mut perms = parts
        .clone()
        .into_iter()
        .filter(|x| match x {
            Part::Num(_) | Part::Rep(_, _) => true,
            _ => false,
        })
        .map(|x| vec![x])
        .collect::<Vec<Vec<Part>>>();

    for _ in 0..2 {
        perms.append(&mut get_next_permutation_layer(
            perms.clone(),
            parts.clone(),
        ));
    }

    let mut total: HashSet<u32> = HashSet::new();

    for i in perms {
        total.insert(calculate_parts(i));
    }
    println!("{}", total.iter().sum::<u32>())
}

fn part2(data: String) {
    let parts = data
        .split(' ')
        .map(|x| Part::new(x.to_string()))
        .collect::<Vec<Part>>();

    let mut frontier: HashSet<u32> = parts
        .clone()
        .into_iter()
        .filter(|x| match x {
            Part::Num(_) | Part::Rep(_, _) => true,
            _ => false,
        })
        .map(|x| calculate_parts(vec![x]))
        .collect::<HashSet<u32>>();

    let mut seen: Vec<u32> = Vec::new();

    loop {
        let mut new: HashSet<u32> = HashSet::new();
        for i in &frontier {
            for part in &parts {
                let num = part.apply(i.clone());
                if !seen.contains(&num) && num < 10000 {
                    new.insert(num.clone());
                    seen.push(num.clone());
                }
            }
        }
        if new.len() == 0 {
            break;
        } else {
            frontier = new;
        }
    }

    println!("{}", seen.into_iter().sum::<u32>())
}

fn main() {
    let data: String = fs::read_to_string("./2026/5/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
