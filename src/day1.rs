use std::cmp::Ordering;

#[aoc_generator(day1)]
fn input_generator(input: &str) -> Vec<u32> {
    let mut out: Vec<u32> = input.lines().map(|s| s.parse().unwrap()).collect();
    out.sort();
    out
}

#[aoc(day1, part1)]
fn two_nums<'s>(input: &'s [u32]) -> Option<u32> {
    for n in input {
        for x in input {
            if n == x {
                continue;
            }
            match (n + x).cmp(&2020) {
                Ordering::Greater => break,
                Ordering::Equal => return Some(n * x),
                Ordering::Less => {}
            }
        }
    }
    None
}

#[aoc(day1, part2)]
fn three_nums<'s>(input: &'s [u32]) -> Option<u32> {
    for n in input {
        for x in input {
            for y in input {
                if n == x || n == y {
                    continue;
                }
                match (n + x + y).cmp(&2020) {
                    Ordering::Greater => break,
                    Ordering::Equal => return Some(n * x * y),
                    Ordering::Less => {}
                }
            }
        }
    }
    None
}
