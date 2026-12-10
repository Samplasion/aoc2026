use std::collections::{BTreeMap, HashMap, VecDeque};
use aoc2026::Harness;

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        7,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day07.txt").to_string());

    Ok(())
}

fn parser(input: String) -> Vec<(String, Location)> {
    let regex = regex::Regex::new(r"(\w+) is (at |between |)(.*)").unwrap();
    let nodes = input.lines().map(|line| {
        let caps = regex.captures(line).unwrap();
        let name = caps[1].to_string();
        let location = match caps[2].to_string().as_str() {
            "at " => {
                let mut parts = caps[3].split(',');
                let x = parts.next().unwrap().parse().unwrap();
                let y = parts.next().unwrap().parse().unwrap();
                Location::Position { x, y }
            },
            "between " => {
                let mut nodes = caps[3].split(" and ");
                Location::Between(nodes.next().unwrap().to_string(), nodes.next().unwrap().to_string())
            },
            "" => {
                let mut parts = caps[3].split(" from ");
                let mut pos = parts.next().unwrap().split(',');
                let dx = pos.next().unwrap().parse().unwrap();
                let dy = pos.next().unwrap().parse().unwrap();
                let anchor = parts.next().unwrap().to_string();
                Location::Offset { dx, dy, anchor }
            },
            x => panic!("Unknown determiner: {}", x),
        };
        (name, location)
    }).collect::<Vec<_>>();
    nodes
}

fn settle(coords: &mut HashMap<String, Location>, starting_from: &str) {
    let mut queue: VecDeque<String> = VecDeque::from([starting_from.to_string()]);

    let append = |queue: &mut VecDeque<String>, node: &str| {
        queue.retain(|n| n != node);
        queue.push_back(node.to_string());
    };

    while let Some(node) = queue.pop_front() {
        println!("reading {}", node);
        let location = &coords[&node];
        // println!("queue: {:?}", &queue);
        // println!("coords: {:?}", &coords);
        // println!("reading {} at {:?}", node, location);
        match location {
            Location::Position { x, y } => {}
            Location::Offset { dx, dy, anchor } => {
                if let Some(Location::Position { x: ax, y: ay }) = coords.get(anchor) {
                    coords.insert(node.to_string(), Location::Position {
                        x: (*ax + *dx as f64) as f64,
                        y: (*ay + *dy as f64) as f64,
                    });
                } else {
                    append(&mut queue, &*anchor.clone());
                    append(&mut queue, &*node.clone());
                }
            }
            Location::Between(a, b) => {
                if let Some(Location::Position { x: ax, y: ay }) = coords.get(a) &&
                    let Some(Location::Position { x: bx, y: by }) = coords.get(b) {
                    let cx = (*ax + *bx) / 2f64;
                    let cy = (*ay + *by) / 2f64;
                    coords.insert(node.to_string(), Location::Position { x: cx, y: cy });
                } else {
                    append(&mut queue, &*a.clone());
                    append(&mut queue, &*b.clone());
                    append(&mut queue, &*node.clone());
                }
            }
        }
    }
}

fn part1(coords: Vec<(String, Location)>) -> String {
    let mut coords = coords.into_iter().collect::<HashMap<_, _>>();
    settle(&mut coords, "SHOVEL");

    if let Some(Location::Position { x, y }) = coords.get("SHOVEL") {
        return format!("{},{}", x, y);
    }

    unreachable!();
}


fn part2(mut coords: Vec<(String, Location)>) -> String {
    /// An equation of the form `left_side = right_side`,
    /// where `left_side` is the sum of `Var * coefficient`, and the right
    /// side is a point.
    struct Eqn {
        left_side: BTreeMap<String, f64>,
        right_side: (f64, f64)
    }

    fn terms(list: &[(String, f64)]) -> BTreeMap<String, f64> {
        let mut map = BTreeMap::new();
        for (name, k) in list {
            *map.entry(name.clone()).or_insert(0.0) += k;
        }
        map
    }


    let mut system = vec![];

    for (name, line) in coords {
        match line {
            Location::Position { x, y } => {
                system.push(Eqn {
                    left_side: terms(&[(name, 1f64)]),
                    right_side: (x, y),
                })
            }
            Location::Offset { dx, dy, anchor } => {
                system.push(Eqn {
                    left_side: terms(&[(name, 1f64), (anchor, -1f64)]),
                    right_side: (dx as f64, dy as f64),
                })
            }
            Location::Between(a, b) => {
                let map = terms(&[(name, 1f64), (a, -0.5f64), (b, -0.5f64)]);
                system.push(Eqn {
                    left_side: map,
                    right_side: (0f64, 0f64),
                })
            }
        }
    }

    "".to_string()
}

#[derive(Debug, Clone, PartialEq)]
enum Location {
    Position { x: f64, y: f64 },
    Offset { dx: i64, dy: i64, anchor: String },
    Between(String, String),
}