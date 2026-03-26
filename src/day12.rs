use std::collections::VecDeque;

#[derive(Debug)]
struct Ship {
    x: i64,
    y: i64,
    dir: VecDeque<ShipDirection>,
}

#[derive(Debug)]
enum ShipDirection {
    North,
    East,
    South,
    West,
}

impl Ship {
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            dir: vec![
                ShipDirection::East,
                ShipDirection::North,
                ShipDirection::West,
                ShipDirection::South,
            ]
            .into(),
        }
    }
}

#[derive(Debug)]
enum Action {
    North(usize),
    South(usize),
    East(usize),
    West(usize),
    Left(usize),
    Right(usize),
    Forward(usize),
}

#[aoc_generator(day12)]
fn input_generator(input: &str) -> Vec<Action> {
    input
        .lines()
        .filter_map(|ln| {
            let n = ln[1..].parse().ok()?;
            ln.chars().next().map(|c| match c {
                'N' => Action::North(n),
                'S' => Action::South(n),
                'E' => Action::East(n),
                'W' => Action::West(n),
                'L' => Action::Left(n),
                'R' => Action::Right(n),
                'F' => Action::Forward(n),
                _ => unreachable!("{}", c),
            })
        })
        .collect()
}

#[aoc(day12, part1)]
fn try_rules(input: &[Action]) -> i64 {
    let mut ship = Ship::new();
    for action in input {
        match action {
            Action::North(n) => ship.y += *n as i64,
            Action::East(n) => ship.x += *n as i64,
            Action::South(n) => ship.y -= *n as i64,
            Action::West(n) => ship.x -= *n as i64,
            Action::Left(n) => ship.dir.rotate_left(n / 90),
            Action::Right(n) => ship.dir.rotate_right(n / 90),
            Action::Forward(n) => {
                if let Some(dir) = ship.dir.front() {
                    match dir {
                        ShipDirection::North => ship.y += *n as i64,
                        ShipDirection::East => ship.x += *n as i64,
                        ShipDirection::South => ship.y -= *n as i64,
                        ShipDirection::West => ship.x -= *n as i64,
                    }
                }
            }
        }
    }
    ship.x.abs() + ship.y.abs()
}

#[derive(Debug)]
struct Waypoint {
    x: i64,
    y: i64,
}

#[aoc(day12, part2)]
fn real_rules(input: &[Action]) -> i64 {
    let mut ship = Ship::new();
    let mut waypoint = Waypoint { x: 10, y: 1 };
    for action in input {
        match action {
            Action::North(n) => waypoint.y += *n as i64,
            Action::East(n) => waypoint.x += *n as i64,
            Action::South(n) => waypoint.y -= *n as i64,
            Action::West(n) => waypoint.x -= *n as i64,
            Action::Left(90) | Action::Right(270) => {
                let temp_x = waypoint.x.clone();
                waypoint.x = -waypoint.y.clone();
                waypoint.y = temp_x;
            }
            Action::Right(90) | Action::Left(270) => {
                let temp_x = waypoint.x.clone();
                waypoint.x = waypoint.y.clone();
                waypoint.y = -temp_x;
            }
            Action::Left(180) | Action::Right(180) => {
                waypoint.x = -waypoint.x;
                waypoint.y = -waypoint.y;
            }
            Action::Forward(n) => {
                for _ in 0..*n {
                    ship.x += waypoint.x;
                    ship.y += waypoint.y;
                }
            }
            _ => unreachable!("unexpected action: {:?}", action),
        }
    }

    ship.x.abs() + ship.y.abs()
}
