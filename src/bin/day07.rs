use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::Div;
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
        let location = &coords[&node];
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


fn part2(coords: Vec<(String, Location)>) -> String {
    // TODO: Eventually move this to utils/math.rs
    const TARGET: &str = "X";

    /// An equation of the form `left_side = right_side`,
    /// where `left_side` is the sum of `Var * coefficient`, and the right
    /// side is a point.
    #[derive(Debug, Clone)]
    struct Eqn {
        left_side: BTreeMap<String, f64>,
        right_side: (f64, f64)
    }

    impl Div<f64> for Eqn {
        type Output = Eqn;

        fn div(self, rhs: f64) -> Self::Output {
            let mut left_side = self.left_side;
            left_side.iter_mut().for_each(|(_, k)| *k /= rhs);
            Eqn {
                left_side,
                right_side: (self.right_side.0 / rhs, self.right_side.1 / rhs),
            }
        }
    }

    /// A pivot is a variable solved in terms of either other variables or a constant.
    struct Pivot {
        name: String,
        eqn: Eqn,
    }

    fn terms(list: &[(String, f64)]) -> BTreeMap<String, f64> {
        let mut map = BTreeMap::new();
        for (name, k) in list {
            *map.entry(name.clone()).or_insert(0.0) += k;
        }
        map
    }

    let mut pivots: Vec<Pivot> = vec![];

    for (name, line) in coords {
        let mut equation = match line {
            Location::Position { x, y } => {
                Eqn {
                    left_side: terms(&[(name, 1f64)]),
                    right_side: (x, y),
                }
            }
            Location::Offset { dx, dy, anchor } => {
                Eqn {
                    left_side: terms(&[(name, 1f64), (anchor, -1f64)]),
                    right_side: (dx as f64, dy as f64),
                }
            }
            Location::Between(a, b) => {
                let map = terms(&[(name, 1f64), (a, -0.5f64), (b, -0.5f64)]);
                Eqn {
                    left_side: map,
                    right_side: (0f64, 0f64),
                }
            }
        };

        for p in &pivots {
            // We find all pivots that are in the equation.
            // For each pivot, we remove the corresponding term in _this_ equation, and
            // substitute the formula for the pivot.
            //
            // Example:
            // A = 2B + 3C + 4
            // X = 3A
            // Which becomes:
            // A - 2B - 3C = 4
            // X - 3A = 0
            // After running this, the result is
            // X - 6B - 9C = -12

            // coefficient is the current coefficient (3 of 3A in the example)
            if let Some(coefficient) = equation.left_side.remove(p.name.as_str()) {
                // (var, k) is the current term in the equation ((2, B) or (3, C) in the example)
                for (var, k) in p.eqn.left_side.iter().filter(|(var, _)| **var != p.name) {
                    // At this point, we substitute p for k*var in the equation.
                    *equation.left_side.entry(var.clone()).or_insert(0.0) -= coefficient * k;
                }
                // As in the example, we subtract the known term from the right side.
                equation.right_side.0 -= coefficient * p.eqn.right_side.0;
                equation.right_side.1 -= coefficient * p.eqn.right_side.1;
            }
        }

        // If we don't filter out ~zero terms, the whole thing blows up.
        equation.left_side.retain(|_, k| k.abs() > 1e-9);

        // Pick one of the terms in this equation that is not the variable we're looking to
        // solve. In school, we'd pick the easiest-looking variable according to the system
        // of equations at hand. Here, we have computers (woohoo!) so we can choose any. We
        // choose the one that has the biggest absolute coefficient.
        let next_pivot = &equation.left_side
            .iter()
            .filter(|(v, _)| **v != TARGET)
            .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
            .or_else(|| {
                let k = equation.left_side.keys().next();
                k.map(|k| (k, &equation.left_side[k]))
            });
        let Some((best_var, best_k)) = next_pivot else { continue };
        let equation = equation.clone().div(**best_k);
        if **best_var == TARGET { return format!("{},{}", equation.right_side.0, equation.right_side.1) };
        pivots.push(Pivot {
            name: (*best_var).clone(),
            eqn: equation,
        })
    }

    for p in &pivots {
        println!("{} = {:?}", p.name, p.eqn.right_side);
    }

    panic!("No solution found");
}

#[derive(Debug, Clone, PartialEq)]
enum Location {
    Position { x: f64, y: f64 },
    Offset { dx: i64, dy: i64, anchor: String },
    Between(String, String),
}