use std::fmt::Debug;
use aoc2026::Harness;
use crate::Instr::{Known, Unknown};

#[derive(Debug, Clone, Hash)]
enum Instr {
    Known(char),
    Unknown,
}

impl Instr {
    fn new(char: char) -> Self {
        match char {
            'r' | 'o' | 'y' | 'b' | 'v' | 'g' => Known(char),
            '?' => Unknown,
            _ => panic!("Invalid instruction: {}", char),
        }
    }
}

impl PartialEq for Instr {
    fn eq(&self, other: &Self) -> bool {
        if let (Known(a), Known(b)) = (self, other) {
            return a == b;
        }
        true
    }
}

impl Eq for Instr {}

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        4,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day04.txt").to_string());

    Ok(())
}

fn parser(input: String) -> Vec<String> {
    return input.lines().map(|line| line.to_string()).collect();
}

fn part1(input: Vec<String>) -> u32 {
    let mut sum: u32 = 0;
    for line in input {
        let mut instructions = Vec::new();
        for char in line.chars() {
            instructions.push(Instr::new(char));
        }
        let cost = shortest_repeating(&instructions);
        sum += cost;
        // println!("{:?} [{}]", instructions, cost);
    }
    sum
}

fn part2(input: Vec<String>) -> u32 {
    part1(vec![input.join("")])
}

fn slice_equals<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a == b)
}

fn group_by_mod<T: PartialEq + Clone>(a: &[T], modulus: usize) -> Vec<Vec<&T>> {
    let mut groups = Vec::new();
    let mut group = Vec::new();

    for item in a {
        if group.len() == modulus {
            groups.push(group);
            group = Vec::new();
        }
        group.push(item);
    }

    if !group.is_empty() {
        let remainder = &a[group.len()..modulus];
        group.extend(remainder);
    }

    groups.push(group);

    groups
}

fn shortest_repeating(a: &[Instr]) -> u32 {
    for i in 1..a.len() {
        let groups = group_by_mod(a, i);
        // let first_group = groups.first().unwrap();
        let concrete = &groups.iter().filter(|g| g.iter().any(|x| match **x {
            Known(_) => true,
            Unknown => false,
        })).cloned().collect::<Vec<_>>();
        if is_homogeneous(&groups) && is_homogeneous(&concrete) {
            return i as u32;
        }
    }
    a.len() as u32
}

fn is_homogeneous<T: PartialEq + Clone>(a: &Vec<Vec<T>>) -> bool {
    if a.is_empty() { return true; }
    for i in 1..a.len() {
        if !slice_equals(&a[i - 1], &a[i]) || !slice_equals(&a[0], &a[i]) {
            return false;
        }
    }
    true
}