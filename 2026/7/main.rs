#[path = "../../utils.rs"]
mod aoc_utils;

use crate::aoc_utils::lines;
use std::collections::HashMap;
use std::fmt::Debug;
use std::fs;

type Cols = HashMap<String, usize>;
type Mat = Vec<Vec<f64>>;
type Res = HashMap<String, Coords>;

#[derive(Clone, Debug)]
struct Coords {
    x: f64,
    y: f64,
}

impl Coords {
    fn fmt(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

enum Eq {
    Eq { a: String, c: Coords },                     // A = value
    Minus { a: String, b: String, d: Coords },       // A - B = value
    DoubleMinus { m: String, a: String, b: String }, // 2M - A - B = 0
}

impl Eq {
    fn parse(lines: Vec<String>) -> Vec<Self> {
        lines
            .into_iter()
            .map(|x| {
                if x.contains(" is at ") {
                    Self::parse_set(x)
                } else if x.contains(" from ") {
                    Self::parse_relative_to(x)
                } else if x.contains(" between ") {
                    Self::parse_between(x)
                } else {
                    panic!("could not parse a line {}", x)
                }
            })
            .collect::<Vec<Eq>>()
    }

    fn parse_set(line: String) -> Self {
        let Some((name, coords)) = line.split_once(" is at ") else {
            panic!("invalid format: set coords line {}", line)
        };

        let Some((x, y)) = coords.split_once(',') else {
            panic!("invalid format: set coords coords {}", line)
        };

        Self::Eq {
            a: name.to_string(),
            c: Coords {
                x: x.parse::<f64>().unwrap(),
                y: y.parse::<f64>().unwrap(),
            },
        }
    }

    fn parse_relative_to(line: String) -> Self {
        let Some((useful, relative_to)) = line.split_once(" from ") else {
            panic!("invalid format: rel coords line {}", line)
        };

        let Some((name, coords)) = useful.split_once(" is ") else {
            panic!("invalid format: rel coords useful {}", line)
        };

        let Some((x, y)) = coords.split_once(',') else {
            panic!("invalid format: rel coords coords {}", line)
        };

        Self::Minus {
            a: name.to_string(),
            b: relative_to.to_string(),
            d: Coords {
                x: x.parse::<f64>().unwrap(),
                y: y.parse::<f64>().unwrap(),
            },
        }
    }

    fn parse_between(line: String) -> Self {
        let Some((name, between)) = line.split_once(" is between ") else {
            panic!("invalid format: between coords between {}", line)
        };

        let Some((n1, n2)) = between.split_once(" and ") else {
            panic!("invalid format: between coords names {}", line)
        };

        Self::DoubleMinus {
            m: name.to_string(),
            a: n1.to_string(),
            b: n2.to_string(),
        }
    }

    fn locs(&self) -> Vec<String> {
        match self {
            Eq::Eq { a, .. } => vec![a.clone()],
            Eq::Minus { a, b, .. } => vec![a.clone(), b.clone()],
            Eq::DoubleMinus { m, a, b } => vec![a.clone(), b.clone(), m.clone()],
        }
    }
}

trait FormMatrix {
    fn form_matrix(&self) -> (Cols, Mat);
}

impl FormMatrix for Vec<Eq> {
    fn form_matrix(&self) -> (Cols, Mat) {
        let mut cols: Cols = HashMap::new();
        for i in self {
            for j in i.locs() {
                let c = cols.len();
                cols.entry(j).or_insert(c);
            }
        }

        let mut matrix = vec![vec![0_f64; cols.len() + 2]; self.len()];

        let names = cols.len();

        for (ind, eq) in self.iter().enumerate() {
            match eq {
                Eq::Eq { a, c } => {
                    matrix[ind][*cols.get(a).unwrap()] = 1_f64;
                    matrix[ind][names] = c.x;
                    matrix[ind][names + 1] = c.y;
                }
                Eq::Minus { a, b, d } => {
                    matrix[ind][*cols.get(a).unwrap()] = 1_f64;
                    matrix[ind][*cols.get(b).unwrap()] = -1_f64;
                    matrix[ind][names] = d.x;
                    matrix[ind][names + 1] = d.y;
                }
                Eq::DoubleMinus { m, a, b } => {
                    matrix[ind][*cols.get(m).unwrap()] = 2_f64;
                    matrix[ind][*cols.get(a).unwrap()] = -1_f64;
                    matrix[ind][*cols.get(b).unwrap()] = -1_f64;
                }
            }
        }

        (cols, matrix)
    }
}

fn subtract_scaled_row(matrix: &mut Mat, source: usize, target: usize, scale: f64) {
    let subtracted = matrix[source]
        .iter()
        .zip(matrix[target].clone())
        .map(|x| x.1 - x.0 * scale)
        .collect::<Vec<f64>>();
    matrix[target] = subtracted;
}

fn zeroish(val: f64) -> bool {
    val.abs() < 10e-10
}

/// Gaussian Elimination
fn solve(_matrix: Mat, cols: Cols) -> Res {
    let mut matrix = _matrix;
    let mut pivot = 0;
    let mut pivots: Vec<(usize, usize)> = Vec::with_capacity(cols.len());
    for k in 0..cols.len() {
        if pivot >= matrix.len() {
            break;
        }

        // find row with biggest value in column k
        let mut biggest_index: usize = pivot;
        for i in pivot..matrix.len() {
            if matrix[i][k].abs() > matrix[biggest_index][k].abs() {
                biggest_index = i;
            }
        }
        if zeroish(matrix[biggest_index][k]) {
            continue;
        } else {
            pivots.push((pivot, k));
        }

        // swap biggest row with pivot
        let temp = matrix[pivot].clone();
        matrix[pivot] = matrix[biggest_index].clone();
        matrix[biggest_index] = temp;

        // subtract biggest row from every row under pivot
        for i in pivot + 1..matrix.len() {
            let fac = matrix[i][k] / matrix[pivot][k];
            subtract_scaled_row(&mut matrix, pivot, i, fac)
        }

        pivot += 1;
    }

    // back subtract
    pivots.reverse();
    for (pivot, k) in pivots {
        for i in (0..pivot).rev() {
            let fac = matrix[i][k] / matrix[pivot][k];
            subtract_scaled_row(&mut matrix, pivot, i, fac)
        }
    }

    // back substitute
    let inverse_cols: HashMap<usize, String> =
        cols.clone().into_iter().map(|(k, v)| (v, k)).collect();
    let mut res: Res = HashMap::new();
    let mut res_len = 0;

    // for each row with only 1 nonzero column, extract that column into results hashmap and zero the row
    // then use the updated list of results to remove nonzero terms from the matrix until there is
    // no change in the results hashmap between loops
    loop {
        for index in 0..matrix.len() {
            let i = matrix.get_mut(index).unwrap();
            let nonzero_cols = i[0..i.len() - 2]
                .iter()
                .zip(0..cols.len())
                .filter_map(|(value, name)| {
                    if !zeroish(*value) {
                        Some(name.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<usize>>();
            if nonzero_cols.len() == 1 {
                let name = inverse_cols.get(&nonzero_cols[0]).unwrap().clone();
                let scale = i[*cols.get(&name).unwrap()];

                res.insert(
                    name.clone(),
                    Coords {
                        x: i[cols.len()] / scale,
                        y: i[cols.len() + 1] / scale,
                    },
                );

                i[cols.len()] = 0_f64;
                i[cols.len() + 1] = 0_f64;
                i[*cols.get(&name).unwrap()] = 0_f64;
            }
        }

        for (name, coords) in &res {
            let ind = *cols.get(name).unwrap();
            for row in 0..matrix.len() {
                let val = matrix[row][ind];
                if val == 0_f64 {
                    matrix[row][cols.len()] -= val * coords.x;
                    matrix[row][cols.len() + 1] -= val * coords.y;
                    matrix[row][ind] = 0_f64;
                }
            }
        }

        if res.len() == res_len {
            break;
        }

        res_len = res.len();
    }

    res
}

fn part1(data: Res) {
    println!("{}", data.get("SHOVEL").unwrap().fmt())
}

fn part2(data: Res) {
    println!("{}", data.get("X").unwrap().fmt())
}

fn main() {
    let data: String = fs::read_to_string("./2026/7/input.txt")
        .expect("Cannot read input file.")
        .trim()
        .to_string();

    let eqs = Eq::parse(lines(data));

    let (cols, mat) = eqs.form_matrix();

    let res = solve(mat, cols);

    part1(res.clone());
    part2(res);
}
