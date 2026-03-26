use std::fmt;

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    Tree,
}

#[derive(Debug)]
struct Map {
    inner: Vec<Cell>,
    pub width: usize,
    pub height: usize,
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::with_capacity(self.inner.len());
        for y in 0..self.height {
            for x in 0..self.width {
                s.push(match self.get(x, y) {
                    Cell::Empty => ' ',
                    Cell::Tree => '',
                });
            }
            s.push('\n');
        }
        writeln!(f, "{}", s)
    }
}

impl Map {
    pub fn get(&self, x: usize, y: usize) -> &Cell {
        &self.inner[x % self.width + y * self.width]
    }
}

#[aoc_generator(day3)]
fn input_generator(input: &str) -> Map {
    Map {
        inner: input
            .chars()
            .filter_map(|c| match c {
                '.' => Some(Cell::Empty),
                '#' => Some(Cell::Tree),
                _ => None,
            })
            .collect(),
        width: input.find('\n').unwrap(),
        height: input.lines().count(),
    }
}

fn slope_count(input: &Map, (sx, sy): (usize, usize)) -> usize {
    (0..)
        .step_by(sx)
        .zip((0..input.height).step_by(sy))
        .filter(|&(x, y)| input.get(x, y) == &Cell::Tree)
        .count()
}

#[aoc(day3, part1)]
fn part1(input: &Map) -> usize {
    println!("{}", input);
    slope_count(input, (3, 1))
}

#[aoc(day3, part2)]
fn part2(input: &Map) -> usize {
    [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|&slope| slope_count(input, slope))
        .product()
}
