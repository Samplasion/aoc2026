use std::collections::HashSet;
use aoc2026::Harness;
use regex::Regex;

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        5,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day05.txt").to_string());

    Ok(())
}

fn parser(input: String) -> Vec<Button> {
    input.split(" ").filter_map(|s| Button::from_str(s)).collect::<Vec<_>>()
}

fn part1(input: Vec<Button>) -> u32 {
    let mut seen = HashSet::new();
    for i in 0..input.len() {
        for j in 0..input.len() {
            for k in 0..input.len() {
                seen.insert(seq_from(seq_from(seq_from("0".to_string(), input[i]), input[j]), input[k]));
            }
        }
    }
    seen.iter().filter_map(|s| s.parse::<u32>().ok()).sum::<u32>()
}

fn part2(input: Vec<Button>) -> u32 {
    run_with_queue(input)
}

fn run_with_queue(input: Vec<Button>, ) -> u32 {
    let mut seen = HashSet::new();
    let mut queue = vec!["0".to_string()];
    while !queue.is_empty() {
        let el = queue.pop().unwrap();
        for button in &input {
            let new = seq_from(el.clone(), button.clone());
            if !seen.contains(&new) {
                seen.insert(new.clone());
                queue.push(new);
            }
        }
    }

    seen.iter().filter_map(|s| s.parse::<u32>().ok()).sum::<u32>()
}

fn seq_from(start: String, with: Button) -> String {
    // if start.len() >= 5 { panic!("too long ({})", start) };
    let old = start.clone();
    let new = match with {
        Button::Value(v) => {
            if start == "0" { return v.to_string() };
            let mut seq = start;
            seq.push_str(&v.to_string());
            seq
        }
        Button::Mult(v) => format!("{}", start.parse::<u32>().unwrap() * v),
        Button::Div(v) => format!("{}", start.parse::<u32>().unwrap() / v),
        Button::Replace(a, b) => {
            start.replace(&a.to_string(), &b.to_string())
        }
        Button::Octal => {
            let parsed = start.parse::<u32>().unwrap();
            format!("{:o}", parsed)
        }
        Button::Backspace => {
            if start.len() > 1 {
                let str = start.chars().rev().skip(1).collect::<String>();
                str.chars().rev().collect()
            } else {
                "0".to_string()
            }
        }
    };

    if new.len() > 4 {
        old.clone()
    } else {
        new
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
enum Button {
    Value(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Octal,
    Backspace
}

impl Button {
    fn from_str(s: &str) -> Option<Button> {
        let regex = Regex::new(r"\[((\d)|\*(\d)|/(\d)|(\d)->(\d)|oct|bksp)]").unwrap();

        if !regex.is_match(s) {
            return None;
        }

        let caps = regex.captures(s)?;
        let cap = caps.get(1)?.as_str();

        if cap.starts_with('o') { return Some(Button::Octal) };
        if cap.starts_with('b') { return Some(Button::Backspace) };
        if cap.starts_with('*') { return Some(Button::Mult(caps.get(3)?.as_str().parse().unwrap())) };
        if cap.starts_with('/') { return Some(Button::Div(caps.get(4)?.as_str().parse().unwrap())) };
        if cap.contains("->") { return Some(Button::Replace(caps.get(5)?.as_str().parse().unwrap(), caps.get(6)?.as_str().parse().unwrap())) };

        Some(Button::Value(caps.get(2)?.as_str().parse().unwrap()))
    }
}