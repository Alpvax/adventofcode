use std::{collections::HashMap, fmt::Display};

use rust_aoc_util::aoc_input;

aoc_input! {
    #[test]#[part(1)] = "obbvb"
    #[test]#[part(1)] = "roygbv"
    #[test]#[part(1)] = "vbgyor"
    #[test]#[part(1)] = "vvvvvv"
    #[test]#[part(2)] = "rybryb"
    #[test]#[part(2)] = "vrvbvg"
    #[test]#[part(2)] = "groovyyoyo"
    #[test]#[part(2)] = "roygbvroygbvroygbv"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Display for Waypoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Waypoint::Red => 'r'.fmt(f),
            Waypoint::Orange => 'o'.fmt(f),
            Waypoint::Yellow => 'y'.fmt(f),
            Waypoint::Green => 'g'.fmt(f),
            Waypoint::Blue => 'b'.fmt(f),
            Waypoint::Violet => 'v'.fmt(f),
        }
    }
}
impl Waypoint {
    fn of(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Invalid character: {c}"),
        }
    }
    fn next_waypoint(&self) -> Self {
        match self {
            Waypoint::Red => Waypoint::Orange,
            Waypoint::Orange => Waypoint::Yellow,
            Waypoint::Yellow => Waypoint::Green,
            Waypoint::Green => Waypoint::Blue,
            Waypoint::Blue => Waypoint::Violet,
            Waypoint::Violet => Waypoint::Red,
        }
    }
    fn length_to(&self, next: Self) -> u8 {
        if self < &next {
            next as u8 - *self as u8
        } else {
            next as u8 + 6 - *self as u8
        }
    }
}
impl Iterator for Waypoint {
    type Item = Self;

    fn next(&mut self) -> Option<Self::Item> {
        let now = *self;
        *self = self.next_waypoint();
        Some(now)
    }
}

fn part1(input: &str) -> usize {
    let mut pos = Waypoint::Red;
    let mut distance = 0;
    for c in input.chars() {
        let next = Waypoint::of(c);
        distance += pos.length_to(next) as usize;
        pos = next;
    }
    distance
}

fn part2(input: &str) -> usize {
    let counts = input.chars().fold(HashMap::<Waypoint, u16>::new(), |mut map, c| {
        *map.entry(Waypoint::of(c)).or_default() += 1;
        map
    });
    let mut pos = Waypoint::Red;
    let mut distance = 6 * counts.get(&pos).copied().unwrap_or_default() as usize;
    for p in [
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ] {
        if let Some(&c) = counts.get(&p) {
            distance += pos.length_to(p) as usize + (c as usize - 1) * 6;
            pos = p;
        }
    }
    distance
}

#[test]
fn test_process() {
    for test in PART1_TEST_INPUTS {
        eprintln!("P1: {test} => {}", part1(test));
    }
    for test in PART2_TEST_INPUTS {
        eprintln!("P2: {test} => {}", part2(test));
    }
}

fn main() {
    let p1 = part1(INPUT);
    let p2 = part2(INPUT);
    println!("Part1: {p1}, Part2: {p2}");
}