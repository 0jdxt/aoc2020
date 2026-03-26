#[derive(Debug)]
enum Bus {
    Active(i64),
    OutOfService,
}

impl Bus {
    pub fn number(&self) -> Option<i64> {
        match self {
            Bus::Active(n) => Some(*n),
            Bus::OutOfService => None,
        }
    }
}

#[aoc_generator(day13)]
fn input_generator(input: &str) -> (i64, Vec<Bus>) {
    let mut lines = input.lines();
    let start = lines.next().unwrap().parse().unwrap();
    let buses = lines
        .next()
        .unwrap()
        .split(',')
        .map(|p| match p {
            "x" => Bus::OutOfService,
            _ => Bus::Active(p.parse().unwrap()),
        })
        .collect();
    (start, buses)
}

#[aoc(day13, part1)]
fn first_bus((start, buses): &(i64, Vec<Bus>)) -> i64 {
    let mut min = i64::MAX;
    let mut bus_num = 0;

    for bus in buses {
        if let Some(n) = bus.number() {
            let time = (start + n + 1) / n * n;
            if time < min {
                min = time;
                bus_num = n;
            }
        }
    }

    bus_num * (min - start)
}

#[aoc(day13, part2)]
fn consecutive_buses((_, buses): &(i64, Vec<Bus>)) -> i64 {
    let mut N = 1;
    for bus in buses {
        if let Some(n) = bus.number() {
            N *= n;
        }
    }

    let mut total = 0;
    for (i, bus) in buses.iter().enumerate() {
        if let Some(n) = bus.number() {
            let ni = n;
            let remainder = (ni - i as i64 % ni) % ni;
            let Ni = N / ni;
            let inv = mod_inv(Ni % ni, ni);
            total += remainder * Ni * inv;
        }
    }

    total % N
}

fn mod_inv(a: i64, m: i64) -> i64 {
    let (mut a0, mut m0) = (a, m);
    let (mut x0, mut x1) = (0, 1);
    while a0 > 1 {
        let q = a0 / m0;
        let t = m0;
        m0 = a0 % m0;
        a0 = t;
        let t = x0;
        x0 = x1 - q * x0;
        x1 = t;
    }
    if x1 < 0 {
        x1 + m
    } else {
        x1
    }
}
