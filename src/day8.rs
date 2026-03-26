#[aoc_generator(day8)]
fn input_generator(input: &str) -> Vec<(String, i32)> {
    input
        .lines()
        .map(|ln| {
            let mut split = ln.split(' ');
            (
                split.next().unwrap().trim().to_string(),
                split.next().unwrap().parse().unwrap(),
            )
        })
        .collect()
}

#[aoc(day8, part1)]
fn run_first_loop(input: &[(String, i32)]) -> i32 {
    let mut acc = 0;
    let mut i = 0;
    let mut counts = vec![false; input.len()];

    while !counts[i] {
        counts[i] = true;
        let (cmd, arg) = &input[i];
        match cmd.as_str() {
            "nop" => i += 1,
            "acc" => {
                acc += *arg;
                i += 1;
            }
            "jmp" => i = (i as i32 + *arg) as usize,
            _ => unreachable!("cmd: {}", cmd),
        }
    }

    acc
}

#[aoc(day8, part2)]
fn fix_op(input: &[(String, i32)]) -> Option<i32> {
    'test: for test_i in 0..input.len() {
        let test_input = (
            match input[test_i].0.as_str() {
                "nop" => "jmp".to_string(),
                "jmp" => "nop".to_string(),
                _ => continue,
            },
            input[test_i].1,
        );

        let mut acc = 0;
        let mut i = 0;
        let mut counts = vec![false; input.len()];

        while i < input.len() {
            if counts[i] {
                continue 'test;
            }
            counts[i] = true;
            let (cmd, arg) = if i == test_i { &test_input } else { &input[i] };
            match cmd.as_str() {
                "nop" => i += 1,
                "acc" => {
                    acc += *arg;
                    i += 1;
                }
                "jmp" => i = (i as i32 + *arg) as usize,
                _ => unreachable!("cmd: {}", cmd),
            }
        }
        return Some(acc);
    }
    None
}
