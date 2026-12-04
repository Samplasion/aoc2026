use std::fmt::Display;
use std::ops::{Sub};
use aoc2026::Harness;

fn main() {
    let harness = Harness::new(
        2,
        parser,
        part1,
        part2,
    );

    harness.run(include_str!("../../inputs/day02.txt").to_string());
}

#[repr(u8)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Copy, Clone)]
enum Color {
    Red = 0, Orange, Yellow, Green, Blue, Violet
}

impl From<u8> for Color {
    fn from(value: u8) -> Self {
        match value {
            0 => Color::Red,
            1 => Color::Orange,
            2 => Color::Yellow,
            3 => Color::Green,
            4 => Color::Blue,
            5 => Color::Violet,
            _ => unreachable!(),
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => unreachable!(),
        }
    }
}

impl Sub<Color> for Color {
    type Output = u32;

    fn sub(self, other: Color) -> Self::Output {
        (self as u32).rem_euclid(6) - (other as u32).rem_euclid(6)
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Red => write!(f, "Red"),
            Color::Orange => write!(f, "Orange"),
            Color::Yellow => write!(f, "Yellow"),
            Color::Green => write!(f, "Green"),
            Color::Blue => write!(f, "Blue"),
            Color::Violet => write!(f, "Violet"),
        }
    }
}

fn parser(input: String) -> Vec<Color> {
    return input.chars().filter(|c| ['r', 'o', 'y', 'b', 'g', 'v'].contains(c)).map(|line| line.into()).collect();
}

fn part1(input: Vec<Color>) -> u32 { simulate(&input) }

fn part2(input: Vec<Color>) -> u32 {
    let mut input = input.clone();
    let orderings = [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ];
    input.sort_by(|a, b| {
        orderings.iter().position(|c| *c == *a).cmp(&orderings.iter().position(|c| *c == *b))
    });

    simulate(&input)
}

fn simulate(input: &[Color]) -> u32 {
    let mut dist: u32 = 0;
    for color in input {
        let current_color: Color = (dist.rem_euclid(6) as u8).into();
        let offset = if (current_color as u8) < (*color as u8) {
            (*color) - (current_color)
        } else {
            6 - (current_color as u32) + (*color as u32)
        };
        dist += offset;
        // println!("Current position: {} [{}], Color: {} [{}]\nCalculated offset = {}\n", current_color, current_color as u8, color, *color as u8, offset);
    }
    dist
}