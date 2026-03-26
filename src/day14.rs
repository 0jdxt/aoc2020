use std::collections::HashMap;

use bitvec::order::Lsb0;
use bitvec::vec::BitVec as BV;

type BitVec = BV<Lsb0, u64>;

#[derive(Debug, Clone)]
struct Mask {
    inner: Vec<(usize, bool)>,
}

impl Mask {
    fn mask(&self, other: &BitVec) -> BitVec {
        let mut out = other.clone();
        for (i, b) in self.inner.clone() {
            out.set(i, b);
        }
        out
    }
}

impl std::iter::FromIterator<char> for Mask {
    fn from_iter<T: IntoIterator<Item = char>>(iter: T) -> Self {
        Self {
            inner: iter
                .into_iter()
                .enumerate()
                .filter_map(|(i, c)| match c {
                    'X' => None,
                    '0' => Some((i, false)),
                    '1' => Some((i, true)),
                    _ => unreachable!("{}", c),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
enum Stmt {
    Mask(Mask),
    Memory(usize, BitVec),
}

impl Stmt {
    fn data(&self) -> Option<&BitVec> {
        match self {
            Stmt::Mask(_) => None,
            Stmt::Memory(_, v) => Some(v),
        }
    }

    fn data_mut(&mut self) -> Option<&mut BitVec> {
        match self {
            Stmt::Mask(_) => None,
            Stmt::Memory(_, v) => Some(v),
        }
    }
}

struct Computer {
    mask: Mask,
    memory: HashMap<usize, BitVec>,
}

#[aoc_generator(day14)]
fn input_generator(input: &str) -> Vec<Stmt> {
    input
        .lines()
        .map(|ln| {
            let mut parts = ln.split(' ');
            match parts.next() {
                Some("mask") => Stmt::Mask(parts.last().unwrap().chars().collect()),
                Some(part) => {
                    let n = parts.last().unwrap().parse().unwrap();
                    let l = part.find('[').unwrap() + 1;
                    let r = part.rfind(']').unwrap();
                    Stmt::Memory(
                        part[l..r].parse().expect("index"),
                        BitVec::from_vec(vec![n]),
                    )
                }
                p => unreachable!("{:?}", p),
            }
        })
        .collect()
}

#[aoc(day14, part1)]
fn two_nums(tokens: &[Stmt]) -> Option<u32> {
    println!("{tokens:?}");
    let mut comp = Computer {
        mask: Mask { inner: vec![] },
        memory: HashMap::new(),
    };
    for stmt in tokens {
        match stmt {
            Stmt::Mask(mask) => comp.mask = mask.clone(),
            Stmt::Memory(i, n) => {
                comp.memory.insert(*i, comp.mask.mask(&n));
            }
        }
    }
    println!("{:?}", comp.memory);
    for bits in comp.memory.values() {
        println!("{bits:?}");
    }
    None
}

// #[aoc(day14, part2)]
// fn three_nums(_: &[Expr]) -> Option<u32> {
//     None
// }
