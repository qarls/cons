// No clap this time!
// Let's take a file input today!
use std::{cmp, env, fs};

#[derive(Debug)]
struct BaseCount {
    a: usize,
    c: usize,
    g: usize,
    t: usize,
}

impl BaseCount {
    fn max_base(&self) -> char {
        let Self { a, c, g, t } = self;
        let max = cmp::max(&a, cmp::max(&c, cmp::max(&g, &t)));
        let base = if *max == a {
            'A'
        } else if *max == c {
            'C'
        } else if *max == g {
            'G'
        } else if *max == t {
            'T'
        } else {
            panic!("Unexpected max base match.")
        };
        base
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = args[1].clone();
    let input = fs::read_to_string(file_path).unwrap();

    let mut strands = Vec::new();
    {
        let iter: Vec<&str> = input.split('>').collect();
        // This separates the DNA strings into the ID and its strands.
        // 0 index is an empty item due to split.
        for i in 1..iter.len() {
            let (_, strand) = iter[i].split_once("\n").unwrap();
            strands.push(strand);
        }
    }

    let strand_len = strands.get(0).unwrap().len();
    let mut pa = String::from("A:");
    let mut pc = String::from("C:");
    let mut pg = String::from("G:");
    let mut pt = String::from("T:");
    let mut consensus = String::new();

    // Count by column then by row
    'newline: for i in 0..strand_len {
        let mut count = BaseCount {
            a: 0,
            c: 0,
            g: 0,
            t: 0,
        };
        // Strands is an iterator over items of &[str]
        for strand in strands.clone() {
            match strand.chars().nth(i).unwrap() {
                'A' => count.a += 1,
                'C' => count.c += 1,
                'G' => count.g += 1,
                'T' => count.t += 1,
                // Apparently Rust considers \n as a single character.
                // This should be more performant than cloning the string without \n.
                '\n' => continue 'newline,
                _ => panic!("Invalid character read, not of: 'ATCG'"),
            }
        }
        consensus = format!("{}{}", consensus, count.max_base());
        pa = format!("{} {}", pa, count.a);
        pc = format!("{} {}", pc, count.c);
        pg = format!("{} {}", pg, count.g);
        pt = format!("{} {}", pt, count.t);
    }
    let output = format!("{}\n{}\n{}\n{}\n{}", consensus, pa, pc, pg, pt);
    println!("{}", output);
}
