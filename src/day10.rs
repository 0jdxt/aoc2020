#[aoc_generator(day10)]
fn input_generator(input: &str) -> Vec<u32> {
    let mut out: Vec<u32> = input.lines().map(|s| s.parse().unwrap()).collect();
    out.sort();
    out.insert(0, 0);
    out.push(out.iter().last().unwrap() + 3);
    out
}

#[aoc(day10, part1)]
fn joltage_diff(input: &[u32]) -> u32 {
    let mut counts = [0; 4];
    let mut curr_adapter = &input[0];
    for adapter in input.iter().skip(1) {
        let diff = adapter - curr_adapter;
        if diff <= 3 {
            counts[diff as usize] += 1;
            curr_adapter = adapter;
        }
    }
    counts[1] * counts[3]
}

#[aoc(day10, part2)]
fn n_arrangements(input: &[u32]) -> u64 {
    let mut counts = vec![0; input.len()];
    counts[input.len() - 1] = 1;

    for i in (0..input.len() - 1).rev() {
        let max = input[i] + 3;
        let mut sum = 0;
        let mut j = i + 1;
        while j < input.len() && input[j] <= max {
            sum += counts[j];
            j += 1;
        }
        counts[i] = sum;
    }
    counts[0]
}
