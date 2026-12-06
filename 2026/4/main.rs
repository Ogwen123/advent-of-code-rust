#[path = "../../utils.rs"]
mod aoc_utils;

use crate::aoc_utils::{line, lines};
use std::cmp::min;
use std::collections::HashSet;
use std::fs;
use std::time::Instant;

fn repeat(seed: String, length: usize) -> String {
    let mut output: String = seed.as_str().repeat((length / seed.len()) + 1);
    output.truncate(length);
    output
}

fn permutate(str: &String, _fillers: Option<Vec<char>>) -> Vec<String> {
    let mut output: Vec<String> = vec![str.clone()];
    // deduped list of non ? characters
    let fillers = if _fillers.is_none() {
        str.chars()
            .filter(|x| x != &'?')
            .collect::<HashSet<char>>()
            .into_iter()
            .collect::<Vec<char>>()
    } else {
        _fillers.unwrap()
    };

    let unknown = str.len() - str.replace('?', "").len();

    for _ in 0..unknown {
        output = output
            .iter()
            .map(|x| {
                fillers
                    .iter()
                    .map(move |y| x.replacen('?', y.to_string().as_str(), 1))
            })
            .flatten()
            .collect::<Vec<String>>();
    }
    output
}

fn compare(candidate: &String, barcode: &String) -> bool {
    let bb = barcode.bytes().collect::<Vec<u8>>();
    let cb = candidate.bytes().collect::<Vec<u8>>();
    for i in 0..min(candidate.len(), barcode.len()) {
        if bb[i] as char != '?' && cb[i] as char != '?' && bb[i] as char != cb[i] as char {
            return false;
        }
    }

    true
}

fn compare_chunked_string(chunks: Vec<String>) -> bool {
    let mut ci = chunks.iter();

    let mut allowed_string: Vec<u8> = "?".repeat(chunks[0].len()).bytes().collect();

    while let Some(curr) = ci.next() {
        for i in curr.chars().enumerate() {
            if i.1 != '?'
                && allowed_string[i.0] as char != '?'
                && i.1 != allowed_string[i.0] as char
            {
                return false;
            }

            if i.1 != '?' && allowed_string[i.0] as char == '?' {
                allowed_string[i.0] = i.1 as u8;
            }
        }
    }

    for chunk in ci {
        if !compare(chunk, &String::from_utf8(allowed_string.clone()).unwrap()) {
            return false;
        }
    }

    true
}

fn part1(data: String) {
    // takes ~165ms
    let mut total = 0;
    // very inefficient way of doing it, part 2 approach is much nicer
    for barcode in lines(data) {
        if barcode.replace('?', "").len() == 0 {
            total += 1;
            continue;
        }

        let mut shortest = barcode.len();
        for perm in permutate(&barcode, None).iter() {
            for i in 1..barcode.len() {
                if compare(&repeat((&perm[0..i]).to_string(), barcode.len()), &barcode) {
                    if i < shortest {
                        shortest = i;
                        break;
                    }
                }
            }
        }

        total += shortest;
    }

    println!("{}", total);
}

fn part2(data: String) {
    // takes ~33ms
    let barcode = line(data);
    for i in 1..barcode.len() {
        let mut chunks: Vec<String> = Vec::with_capacity((barcode.len() / i) + 1);

        for j in 0..(barcode.len() / i) {
            chunks.push(barcode[(i * j)..(i * j + i)].to_string())
        }
        chunks.push(barcode[((barcode.len() / i) * i)..].to_string());

        if compare_chunked_string(chunks) {
            println!("{}", i);
            return;
        }
    }
    println!("{}", 0)
}

fn main() {
    let data: String = fs::read_to_string("./2026/4/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    part1(data.clone());
    part2(data);
}
