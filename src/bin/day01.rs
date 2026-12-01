use std::collections::HashMap;

use aoc_2026::{read_input, run_part};

fn main() {
    let input = read_input(1);

    let parsed_input = parse(&input);

    run_part("Part 1", || part1(&parsed_input));
    run_part("Part 2", || part2(&parsed_input));
}

fn parse(input: &str) -> Vec<(&str, i32)> {
    let mut id_frequencies = HashMap::new();

    for id in input.lines() {
        id_frequencies
            .entry(id)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }
    let mut id_frequencies: Vec<_> = id_frequencies.into_iter().collect();
    id_frequencies.sort_by(|a, b| b.1.cmp(&a.1));

    id_frequencies
}

fn part1(id_frequencies: &Vec<(&str, i32)>) -> u64 {
    id_frequencies[0].0.parse::<u64>().unwrap()
        * id_frequencies[1].0.parse::<u64>().unwrap()
        * id_frequencies[2].0.parse::<u64>().unwrap()
}

fn part2(id_frequencies: &Vec<(&str, i32)>) -> u64 {
    let n = id_frequencies.len();
    id_frequencies[n - 1].0.parse::<u64>().unwrap()
        * id_frequencies[n - 2].0.parse::<u64>().unwrap()
        * id_frequencies[n - 3].0.parse::<u64>().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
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
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
