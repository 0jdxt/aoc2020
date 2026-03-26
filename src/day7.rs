use std::collections::HashMap;

#[aoc_generator(day7)]
fn input_generator(input: &str) -> HashMap<String, Vec<(String, u32)>> {
    input
        .lines()
        .map(|ln| {
            let mut split = ln.split("bags contain");
            let bag = split.next().unwrap();
            let contains = split
                .next()
                .unwrap()
                .split(',')
                .filter_map(|ibag| {
                    let ibag = ibag.trim();
                    let (n, rest) = ibag.split_at(ibag.find(' ').unwrap());
                    let (ibag, _) = rest.split_at(ibag.rfind(' ').unwrap());
                    Some((ibag.trim().to_string(), n.parse().ok()?))
                })
                .collect();
            (bag.trim().to_string(), contains)
        })
        .collect()
}

#[aoc(day7, part1)]
fn at_least_one_shiny_bag(input: &HashMap<String, Vec<(String, u32)>>) -> usize {
    fn find_bag<'c, 'cc>(
        target: &str,
        curr: &'c str,
        input: &'c HashMap<String, Vec<(String, u32)>>,
        count_cache: &'cc mut HashMap<&'c str, bool>,
    ) -> bool {
        if curr == target {
            true
        } else if let Some(&val) = count_cache.get(curr) {
            val
        } else {
            let this_rules = &input[curr];
            let found = this_rules
                .iter()
                .any(|(rbag, _)| find_bag(target, rbag, input, count_cache));
            count_cache.insert(curr, found);
            found
        }
    }

    let mut count_cache = HashMap::with_capacity(input.len());
    input
        .keys()
        .filter(|bag| {
            bag.as_str() != "shiny gold" && find_bag("shiny gold", bag, input, &mut count_cache)
        })
        .count()
}

#[aoc(day7, part2)]
fn how_many_shiny_bags(input: &HashMap<String, Vec<(String, u32)>>) -> u32 {
    fn count_bags<'c, 'cc>(
        curr: &'c str,
        input: &'c HashMap<String, Vec<(String, u32)>>,
        count_cache: &'cc mut HashMap<&'c str, u32>,
    ) -> u32 {
        if let Some(&val) = count_cache.get(curr) {
            val
        } else {
            let found = input[curr]
                .iter()
                .map(|(rbag, n)| n + n * count_bags(rbag, input, count_cache))
                .sum();
            count_cache.insert(curr, found);
            found
        }
    }

    let mut count_cache = HashMap::with_capacity(input.len());
    count_bags("shiny gold", input, &mut count_cache)
}
