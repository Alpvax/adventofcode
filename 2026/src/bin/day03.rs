use rust_aoc_util::aoc_input;


aoc_input!{
    #[test] =
r"#...#
.....
.....
.....
#...#"
#[test] =
r".#..#
.....
.....
.#..#
....."
#[test] =
r".....
.....
.##..
.##..
....."
#[test] =
r"#.###
.##.#
##.##
.#.#.
.##.#"
}

fn count_squares(input: &str) -> usize {
    let lines = input.lines().map(|s| s.trim().as_bytes()).collect::<Vec<_>>();
    let w = lines[0].len();
    let h = lines.len();
    let min = core::cmp::min(w, h);
    let mut count = 0;
    for l in 1..min {
        for i in 0..w - l {
            for j in 0..h - l {
                if lines[j][i] == b'#'
                && lines[j][i + l] == b'#'
                && lines[j + l][i] == b'#'
                && lines[j + l][i + l] == b'#' {
                    count += 1;
                }
            }
        }
    }
    count
}

#[test]
fn process_tests() {
    for test in ALL_TEST_INPUTS {
        eprintln!("P1:\n{test} => {}", count_squares(test));
    }
}

fn main() {
    let p1 = count_squares(INPUT);
    let p2 = 0;//part2(INPUT);
    println!("Part1: {p1}, Part2: {p2}");
}