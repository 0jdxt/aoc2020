use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug)]
struct Passport {
    byr: u32,
    iyr: u32,
    eyr: u32,
    hgt: String,
    hcl: String,
    ecl: String,
    pid: String,
    cid: Option<u32>,
}

impl FromStr for Passport {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let fields: HashMap<&str, &str> = s
            .split_whitespace()
            .map(|f| {
                let mut iter = f.split(':');
                (iter.next().unwrap(), iter.next().unwrap())
            })
            .collect();

        macro_rules! get_field {
            (parse $f:expr) => {{
                match fields.get($f) {
                    Some(field) => Ok(field.parse().unwrap()),
                    None => Err($f),
                }
            }};
            (clone $f:expr) => {{
                match fields.get($f) {
                    Some(field) => Ok(field.trim().clone().into()),
                    None => Err($f),
                }
            }};
        }

        Ok(Self {
            byr: get_field!(parse "byr")?,
            iyr: get_field!(parse "iyr")?,
            eyr: get_field!(parse "eyr")?,
            hgt: get_field!(clone "hgt")?,
            hcl: get_field!(clone "hcl")?,
            ecl: get_field!(clone "ecl")?,
            pid: get_field!(clone "pid")?,
            cid: fields.get("cid").map(|s| s.parse().unwrap()),
        })
    }
}

#[aoc_generator(day4)]
fn input_generator(input: &str) -> Vec<Passport> {
    input.split("\n\n").filter_map(|s| s.parse().ok()).collect()
}

#[aoc(day4, part1)]
fn passports(input: &[Passport]) -> usize {
    input.len()
}

#[aoc(day4, part2)]
fn validate(input: &[Passport]) -> usize {
    input
        .iter()
        .filter(|p| {
            p.hcl.len() == 7
                && p.ecl.len() == 3
                && p.pid.len() == 9
                && p.pid.chars().all(char::is_numeric)
                && (1920..=2002).contains(&p.byr)
                && (2010..=2020).contains(&p.iyr)
                && (2020..=2030).contains(&p.eyr)
                && ["amb", "blu", "brn", "grn", "gry", "hzl", "oth"].contains(&p.ecl.as_str())
                && {
                    p.hgt.ends_with("in")
                        && p.hgt
                            .split('i')
                            .next()
                            .unwrap()
                            .parse()
                            .map(|n| (59..=76).contains(&n))
                            .unwrap_or(false)
                        || p.hgt.ends_with("cm")
                            && p.hgt
                                .split('c')
                                .next()
                                .unwrap()
                                .parse()
                                .map(|n| (150..=193).contains(&n))
                                .unwrap_or(false)
                }
                && {
                    let mut chars = p.hcl.chars();
                    chars.next() == Some('#') && chars.all(|c| c.is_ascii_hexdigit())
                }
        })
        .count()
}
