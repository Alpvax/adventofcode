use std::collections::HashMap;

use rust_aoc_util::aoc_input;

aoc_input! {
    #[test] TEST_INPUT =
r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
}

fn parse(input: &str) -> Vec<usize> {
    let freq = input.lines().fold(HashMap::<usize, usize>::new(), |mut freq, line| {
        match line.trim().parse() {
            Ok(key) => *freq.entry(key).or_default() += 1,
            Err(e) => eprintln!("error parsing \"{line}\": {e}"),
        }
        freq
    });
    let mut items = freq.keys().copied().collect::<Vec<_>>();
    items.sort_by_cached_key(|k| freq.get(k).unwrap());
    items
}

fn process(input: &str) -> (usize, usize) {
    let items = parse(input);
    (
        items[items.len() - 3..].iter().fold(1, core::ops::Mul::mul),
        items[..3].iter().fold(1, core::ops::Mul::mul),
    )
}

#[test]
fn process_tests() {
    let (p1, p2) = process(TEST_INPUT);
    assert_eq!(p1, 186276, "Part 1 incorrect");
    assert_eq!(p2, 193050, "Part 2 incorrect");
}


fn main() {
    let (p1, p2) = process(INPUT);
    println!("Part1: {p1}\nPart2: {p2}")
}