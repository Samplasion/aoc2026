use dashmap::DashMap;
use aoc2026::Harness;

fn main() {
    let harness = Harness::new(
        1,
        parser,
        part1,
        part2,
    );

    harness.run(include_str!("../../inputs/day01.txt").to_string());
}

fn parser(input: String) -> Vec<u16> {
    return input.lines().map(|line| line.parse().unwrap()).collect();
}

fn part1(input: Vec<u16>) -> u32 {
    let occurrences: DashMap<u16, u8> = DashMap::new();
    for num in input {
        let mut count = occurrences.entry(num).or_insert(0);
        *count += 1;
    }

    let mut keys = occurrences.into_iter().collect::<Vec<_>>();
    keys.sort_by(|a, b| a.1.cmp(&b.1).reverse());
    return keys.iter().take(3).map(|k| k.0 as u32).product::<u32>();
}

fn part2(input: Vec<u16>) -> u32 {
    let occurrences: DashMap<u16, u8> = DashMap::new();
    for num in input {
        let mut count = occurrences.entry(num).or_insert(0);
        *count += 1;
    }

    let mut keys = occurrences.into_iter().collect::<Vec<_>>();
    keys.sort_by(|a, b| a.1.cmp(&b.1));
    return keys.iter().take(3).map(|k| k.0 as u32).product::<u32>();
}