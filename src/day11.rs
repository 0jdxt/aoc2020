#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Cell {
    Floor,
    Empty,
    Occupied,
}

impl Cell {
    pub fn is_occupied(self) -> bool {
        matches!(self, Cell::Occupied)
    }

    pub fn _is_empty(self) -> bool {
        matches!(self, Cell::Empty)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Grid {
    inner: Vec<Cell>,
    width: usize,
    height: usize,
}

fn _print_grid(grid: &Grid) {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            print!(
                "{}",
                match grid.get(x, y).unwrap() {
                    Cell::Empty => 'L',
                    Cell::Occupied => '#',
                    Cell::Floor => '.',
                }
            );
        }
        println!();
    }
    println!();
}

impl Grid {
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width {
            None
        } else {
            Some(x + y * self.width)
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&Cell> {
        self.inner.get(self.index(x, y)?)
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let i = self.index(x, y)?;
        self.inner.get_mut(i)
    }

    pub fn set(&mut self, x: usize, y: usize, val: Cell) -> Option<Cell> {
        let curr = self.get_mut(x, y)?;
        Some(std::mem::replace(curr, val))
    }

    pub fn count_neighbours(&self, x: usize, y: usize) -> usize {
        let offsets = [Offset::MinusOne, Offset::Zero, Offset::One];

        let mut count = 0;
        for x_off in &offsets {
            for y_off in &offsets {
                if let (Offset::Zero, Offset::Zero) = (x_off, y_off) {
                    continue;
                }

                let x = match x_off {
                    Offset::MinusOne => {
                        if let Some(x) = x.checked_sub(1) {
                            x
                        } else {
                            continue;
                        }
                    }
                    Offset::Zero => x,
                    Offset::One => x + 1,
                };
                let y = match y_off {
                    Offset::MinusOne => {
                        if let Some(y) = y.checked_sub(1) {
                            y
                        } else {
                            continue;
                        }
                    }
                    Offset::Zero => y,
                    Offset::One => y + 1,
                };
                if let Some(cell) = self.get(x, y) {
                    count += usize::from(cell.is_occupied());
                }
            }
        }
        count
    }

    pub fn occupied(&self) -> usize {
        self.inner.iter().filter(|cell| cell.is_occupied()).count()
    }
}

#[derive(Debug)]
enum Offset {
    MinusOne,
    Zero,
    One,
}

#[aoc_generator(day11)]
fn input_generator(input: &str) -> Grid {
    Grid {
        inner: input
            .chars()
            .filter_map(|c| match c {
                'L' => Some(Cell::Empty),
                '#' => Some(Cell::Occupied),
                '.' => Some(Cell::Floor),
                '\n' => None,
                _ => unreachable!("expected '#', '.' or 'L': {}", c),
            })
            .collect(),
        width: input.find('\n').unwrap(),
        height: input.lines().count(),
    }
}

#[aoc(day11, part1)]
fn stabilise(input: &Grid) -> usize {
    let mut old_grid = input.clone();
    let mut grid = old_grid.clone();

    let mut count = 1;
    while count != 0 {
        count = 0;
        for x in 0..old_grid.width() {
            for y in 0..old_grid.height() {
                match old_grid.get(x, y).unwrap() {
                    Cell::Floor => {}
                    Cell::Empty => {
                        if old_grid.count_neighbours(x, y) == 0 {
                            let _ = grid.set(x, y, Cell::Occupied).unwrap();
                            count += 1;
                        }
                    }
                    Cell::Occupied => {
                        if old_grid.count_neighbours(x, y) > 3 {
                            let _ = grid.set(x, y, Cell::Empty).unwrap();
                            count += 1;
                        }
                    }
                }
            }
        }
        // print_grid(&old_grid);
        old_grid = grid.clone();
    }
    old_grid.occupied()
}

#[aoc(day11, part2)]
fn new_rules(input: &Grid) -> usize {
    // todo!();
    let mut old_grid = input.clone();
    let mut grid = old_grid.clone();

    let mut count = 1;
    while count != 0 {
        count = 0;
        for x in 0..old_grid.width() {
            for y in 0..old_grid.height() {
                match old_grid.get(x, y).unwrap() {
                    Cell::Floor => {}
                    Cell::Empty => {
                        if old_grid.count_neighbours(x, y) == 0 {
                            let _ = grid.set(x, y, Cell::Occupied).unwrap();
                            count += 1;
                        }
                    }
                    Cell::Occupied => {
                        if old_grid.count_neighbours(x, y) > 4 {
                            let _ = grid.set(x, y, Cell::Empty).unwrap();
                            count += 1;
                        }
                    }
                }
            }
        }
        // print_grid(&old_grid);
        old_grid = grid.clone();
    }
    old_grid.occupied()
}
