#[derive(Debug)]
struct Policy {
    pub min: usize,
    pub max: usize,
    pub target: char,
}

#[aoc_generator(day2)]
fn input_generator(input: &str) -> Vec<(Policy, String)> {
    input
        .lines()
        .map(|s| {
            let range = s.find('-').unwrap();
            let split = s.find(' ').unwrap();
            (
                Policy {
                    min: (s[0..range].parse().unwrap()),
                    max: (s[range + 1..split].parse().unwrap()),
                    target: s.chars().nth(split + 1).unwrap(),
                },
                s[(s.rfind(' ').unwrap() + 1)..].into(),
            )
        })
        .collect()
}

#[aoc(day2, part1)]
fn part1(input: &[(Policy, String)]) -> usize {
    input
        .iter()
        .filter(|&(Policy { min, max, target }, s)| {
            let n_target = s.chars().filter(|c| c == target).count();
            min <= &n_target && &n_target <= max
        })
        .count()
}

#[aoc(day2, part2)]
fn part2(input: &[(Policy, String)]) -> usize {
    input
        .iter()
        .filter(|(Policy { min, max, target }, s)| {
            let mut chars = s.chars();
            let first = chars.nth(min - 1).unwrap();
            let second = chars.nth(max - 1 - min).unwrap();
            first != second && (&first == target || &second == target)
        })
        .count()
}
