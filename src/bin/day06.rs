use std::collections::{HashMap, HashSet};
use std::ops::AddAssign;
use aoc2026::Harness;
use regex::Regex;
use aoc2026::utils::graphs::{Graph, Unordered};

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        6,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day06.txt").to_string());

    Ok(())
}

fn parser(input: String) -> Graph<Unordered, String> {
    let adjacencies = input.lines().map(|line| {
        let mut parts = line.split("-").collect::<Vec<_>>();
        let src = parts.remove(0).parse::<u16>().unwrap();
        let destinations = parts.remove(0).split(",").map(|s| s.parse::<u16>().unwrap()).collect::<Vec<_>>();
        destinations.into_iter().map(|dest| (src, dest)).collect::<Vec<_>>()
    }).flatten().collect::<Vec<_>>();


    let mut g = Graph::new_unordered();
    let max = adjacencies.iter().map(|(src, dest)| src.max(dest)).max().unwrap();
    for i in 1..=*max {
        g.add_node(i.to_string());
    }

    for (src, dest) in adjacencies {
        g.add_edge((src - 1) as usize, (dest - 1) as usize);
    }
    g
}

fn part1(input: Graph<Unordered, String>) -> String {
    let fw = input.floyd_warshall();
    let mut distance_sum_per_node = HashMap::new();
    for dist in fw.into_iter() {
        if dist.src == dist.dest { continue; }
        distance_sum_per_node.entry(dist.src).or_insert(0).add_assign(dist.distance);
    }
    input.get_node_value(*distance_sum_per_node.iter().min_by(|(_, a), (_, b)| a.cmp(b)).unwrap().0).clone()
}

fn part2(input: Graph<Unordered, String>) -> u32 {
    0
}