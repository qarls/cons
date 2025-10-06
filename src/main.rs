// No clap this time!
// Let's take a file input today!
use std::env;
use std::fs;

#[derive(Debug)]
struct BaseCount {
    a: usize,
    c: usize,
    g: usize,
    t: usize,
}

impl BaseCount {
    fn max_base (self) -> char {
        let mut max = self.a;
        let mut base = 'A';
        if self.c > self.max {
            max = self.c;
            base = 'C';
        }
        if self.g > self.max {
            max = self.g;
            base = 'G';
        }
        if self.t > self.max {
            max = self.t;
            base = 'G';
        }
        return base;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = args[1].clone();
    let contents = fs::read_to_string(file_path).unwrap();
    let lines = contents.lines();
    let strands = lines.filter(|x| !x.starts_with('>'));

    // Count length of first strand
    let strand_len = strands.clone().next().unwrap().len();
    let mut counts: Vec<BaseCount> = Vec::with_capacity(strand_len);

    // Count by column then by row
    for i in 0..strand_len {
        let mut count = BaseCount {
            a: 0,
            c: 0,
            g: 0,
            t: 0,
        };
        // Recall Strands is an iterator over items of &[str]
        // as_bytes() allows us to index over ASCII (single bytes)
        // 
        // Due to this being string slice, clones should not be expensive(?)
        for strand in strands.clone() { 
            match strand.chars().nth(i).unwrap() {
                'A' => count.a += 1,
                'C' => count.c += 1,
                'G' => count.g += 1,
                'T' => count.t += 1,
                _ => panic!("Invalid character read, not of: 'ATCG'"),
            }
            println!
        }
        counts.push(count);
    }

    let output {
        let mut consensus = String::new();
        for count in counts {
            consensus = format!("{} {}", consensus, max_base);
        }

        let mut profile_a = String::from("A:");
        let mut profile_c = String::from("C:");
        let mut profile_g = String::from("G:");
        let mut profile_t = String::from("T:");
        for count in counts {
            
        }
    }
}
