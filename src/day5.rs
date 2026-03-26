#[aoc_generator(day5)]
fn input_generator(input: &str) -> Vec<u32> {
    let mut out: Vec<u32> = input
        .lines()
        .map(|s| {
            let mut row = (0, 127);
            let mut col = (0, 7);
            for c in s.chars() {
                match c {
                    'F' => row.1 -= (row.1 - row.0) / 2 + 1,
                    'B' => row.0 += (row.1 - row.0) / 2 + 1,
                    'L' => col.1 -= (col.1 - col.0) / 2 + 1,
                    'R' => col.0 += (col.1 - col.0) / 2 + 1,
                    c => unreachable!("{}", c),
                }
            }
            row.0 * 8 + col.0
        })
        .collect();
    out.sort();
    out
}

#[aoc(day5, part1)]
fn highest_seat(seats: &[u32]) -> u32 {
    *seats.iter().last().unwrap()
}

#[aoc(day5, part2)]
fn find_missing_seat(seats: &[u32]) -> u32 {
    for w in seats.windows(2) {
        if w[1] - w[0] == 2 {
            return w[0] + 1;
        }
    }
    0
}
