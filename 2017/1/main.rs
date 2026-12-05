use std::fs;

fn main() {
    let data: String = fs::read_to_string("./2017/1/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();
    let copy = data.clone();
    let mut digits: Vec<&str> = copy
        .split("")
        .collect::<Vec<&str>>()
        .into_iter()
        .filter(|x| x.len() > 0)
        .collect();
    digits.push(digits[0]);
    let mut sum: usize = 0;

    for i in 0..digits.len() - 1 {
        let d1: usize = digits[i].parse::<usize>().unwrap();
        let d2: usize = digits[i + 1].parse::<usize>().unwrap();

        if d1 == d2 {
            sum += d1
        }
    }

    println!("{}", sum);

    let digits_2: Vec<&str> = data
        .split("")
        .collect::<Vec<&str>>()
        .into_iter()
        .filter(|x| x.len() > 0)
        .collect();
    let mut sum_2: usize = 0;
    for i in 0..digits_2.len() {
        let index_1 = i;
        let index_2 = (i + digits_2.len() / 2) % (digits_2.len());

        let d1: usize = digits_2[index_1].parse::<usize>().unwrap();
        let d2: usize = digits_2[index_2].parse::<usize>().unwrap();
        if d1 == d2 {
            sum_2 += d1
        }
    }
    println!("{}", sum_2)
}
