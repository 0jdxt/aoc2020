use std::collections::BTreeSet;

#[aoc_generator(day6)]
fn input_generator(input: &str) -> Vec<Vec<BTreeSet<char>>> {
    input
        .split("\n\n")
        .map(|s| s.lines().map(|ln| ln.chars().collect()).collect())
        .collect()
}

#[aoc(day6, part1)]
fn counts(input: &[Vec<BTreeSet<char>>]) -> usize {
    input
        .iter()
        .map(|inner| {
            inner
                .iter()
                .fold(inner[0].clone(), |o, c| o.union(&c).cloned().collect())
                .len()
        })
        .sum()
}
#[aoc(day6, part2)]
fn union_counts(input: &[Vec<BTreeSet<char>>]) -> usize {
    input
        .iter()
        .map(|inner| {
            inner
                .iter()
                .fold(inner[0].clone(), |o, c| {
                    o.intersection(&c).cloned().collect()
                })
                .len()
        })
        .sum()
}
