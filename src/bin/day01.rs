use std::collections::HashMap;

use aoc_2026::{read_input, run_part};

fn main() {
    let input = read_input(1);

    let parsed_input = parse(&input);

    run_part("Part 1", || part1(&parsed_input));
    run_part("Part 2", || part2(&parsed_input));
}

fn parse(input: &str) -> Vec<u64> {
    let mut id_frequencies = HashMap::new();

    for id in input.lines() {
        *id_frequencies.entry(id).or_insert(0usize) += 1;
    }
    let mut id_frequencies: Vec<_> = id_frequencies.into_iter().collect();
    id_frequencies.sort_unstable_by_key(|&(_, count)| count);

    id_frequencies
        .into_iter()
        .map(|(id, _)| id.parse().unwrap())
        .collect()
}

fn product_of_first_three<'a>(sorted_ids: impl IntoIterator<Item = &'a u64>) -> u64 {
    sorted_ids.into_iter().take(3).product()
}

fn part1(sorted_ids: &[u64]) -> u64 {
    product_of_first_three(sorted_ids.iter().rev())
}

fn part2(sorted_ids: &[u64]) -> u64 {
    product_of_first_three(sorted_ids)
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
