use std::collections::HashMap;
use std::fs;

type Seq = HashMap<char, u32>;
type Ind = HashMap<u32, char>;

fn dist(seq: &Seq, current: &char, target: &char) -> u32 {
    let c = seq.get(current).unwrap();
    let t = seq.get(target).unwrap();

    if t < c {
        return seq.len() as u32 - (c - t);
    } else if t == c {
        return seq.len() as u32;
    } else {
        return t - c;
    }
}

fn part1(data: String) {
    let mut distance: u32 = 0;
    let mut looking_at = 'r';

    let seq: Seq = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    for target in data.chars() {
        distance += dist(&seq, &looking_at, &target);
        looking_at = target;
    }

    println!("{}", distance);
}

fn part2(data: String) {
    let mut distance = 0;

    let seq1: Seq = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let seq2: Ind = HashMap::from([(0, 'r'), (1, 'o'), (2, 'y'), (3, 'g'), (4, 'b'), (5, 'v')]);

    let mut count: Seq = HashMap::new();

    for i in data.chars() {
        count.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut looking_at = 'r';

    loop {
        for i in 0..6 {
            let next_index = ((*seq1.get(&looking_at).unwrap() as i32 - i).rem_euclid(6)) as u32;
            let next = seq2.get(&next_index).unwrap();

            match count.get_mut(next) {
                Some(x) if x > &mut 0 => {
                    *x -= 1;
                    distance += dist(&seq1, &looking_at, next);
                    looking_at = next.clone();
                    break;
                }
                _ => {
                    continue;
                }
            }
        }
        if count.iter().map(|x| x.1).sum::<u32>() == 0 {
            break;
        }
    }

    println!("{}", distance);
}

fn main() {
    let data: String = fs::read_to_string("./2026/2/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
