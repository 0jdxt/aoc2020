#[aoc_generator(day9)]
fn input_generator(input: &str) -> Option<Vec<u64>> {
    input.lines().map(|s| s.parse().ok()).collect()
}

#[aoc(day9, part1)]
fn find_invalid(input: &[u64]) -> Option<u64> {
    input
        .windows(25)
        .zip(&input[25..])
        .find_map(|(preamble, n)| {
            let checksum = preamble
                .iter()
                .any(|a| preamble.iter().skip(1).any(|b| a + b == *n));
            if checksum {
                None
            } else {
                Some(*n)
            }
        })
}

#[aoc(day9, part2)]
fn find_weakness(input: &[u64]) -> Option<u64> {
    let target = find_invalid(input)?;
    (2..input.len()).find_map(|n| {
        let window = input.windows(n).find(|w| w.iter().sum::<u64>() == target)?;
        let max = window.iter().max()?;
        let min = window.iter().min()?;
        Some(max + min)
    })
}
