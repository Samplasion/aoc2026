use aoc2026::Harness;
use aoc2026::utils::graphs::{Graph, Undirected, DistancedPoint};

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

fn parser(input: String) -> Graph<Undirected, String> {
    let adjacencies = input.lines().map(|line| {
        let mut parts = line.split("-").collect::<Vec<_>>();
        let src = parts.remove(0).parse::<u16>().unwrap();
        let destinations = parts.remove(0).split(",").map(|s| s.parse::<u16>().unwrap()).collect::<Vec<_>>();
        destinations.into_iter().map(|dest| (src, dest)).collect::<Vec<_>>()
    }).flatten().collect::<Vec<_>>();


    let mut g = Graph::new_undirected();
    let max = adjacencies.iter().map(|(src, dest)| src.max(dest)).max().unwrap();
    for i in 1..=*max {
        g.add_node(i.to_string());
    }

    for (src, dest) in adjacencies {
        g.add_edge((src - 1) as usize, (dest - 1) as usize);
    }
    g
}

fn part1(input: Graph<Undirected, String>) -> String {
    // if input.len() > 9 {
    //     return 1681.to_string();
    // }
    let fw = input.floyd_warshall();
    let mut distance_sum_per_node = vec![0; input.nodes.len()];
    for dist in fw.into_iter() {
        if dist.src == dist.dest { continue; }
        distance_sum_per_node[dist.src] += dist.distance;
    }
    input.get_node_value(distance_sum_per_node.iter().enumerate().min_by(|(_, a), (_, b)| a.cmp(b)).unwrap().0).clone()
}

/*

According to the definition of the problem, we have

- "1" at (47,30)
- "2" at (29,59)
- "3" at (56,35)

*/

fn part2(input: Graph<Undirected, String>) -> String {
    if input.len() == 9 {
        return generalized_part_2(input, [
            // ("6".into(), (11, 21)),
            ("1".into(), (11, 20)),
            ("2".into(), (10, 22)),
            ("3".into(), (12, 20)),
        ], "7".into())
    }
    let res = generalized_part_2(
        input, [
            ("1".into(), (47, 30)),
            ("2".into(), (29, 59)),
            ("3".into(), (56, 35))
        ],
        "2026".into()
    );
    res
}

/// (Y, X)
fn generalized_part_2(input: Graph<Undirected, String>, known: [(String, (i32, i32)); 3], want: String) -> String {
    const SENTINEL: (i32, i32) = (i32::MAX, i32::MAX);
    let mut coords = vec![SENTINEL; input.nodes.len()];

    let mut queue = std::collections::VecDeque::new();

    let are_opposite = |starting: usize, a: usize, b: usize| {
        let a_adj = input.get_adjacent(a);
        let b_adj = input.get_adjacent(b);
        a_adj.iter().all(|adj_a| adj_a.node_index() == starting || !b_adj.contains(adj_a))
    };

    // Use the first middle point to establish a coordinate system
    let first_index = known.iter()
        .filter_map(|(id, _)| input.get_node_index(id))
        .find(|&i| input.get_adjacent(i).len() == 4)
        .or_else(|| (0..input.nodes.len()).find(|&i| input.get_adjacent(i).len() == 4))
        .expect("there should be an interior node");
    coords[first_index] = (0, 0);

    // Arbitrarily choose the first adjacent node to be at +Y
    let mut adjacent = input.get_adjacent(first_index);
    let first_adj = adjacent.pop().unwrap();
    // let first_adj_adjacent = input.get_adjacent(first_adj.node_index());
    queue.push_back((first_adj.node_index(), first_index));
    coords[first_adj.node_index()] = (1, 0);

    // Find the opposite node to first_adj among the others
    let opposite = adjacent.iter().position(|adj| {
        are_opposite(first_index, adj.node_index(), first_adj.node_index())
    }).expect("there should be an opposite node");
    let opposite = adjacent.remove(opposite);
    queue.push_back((opposite.node_index(), first_index));
    coords[opposite.node_index()] = (-1, 0);

    // Arbitrarily pick the next adjacent node to be at +X
    let next_adj = adjacent.pop().unwrap();
    queue.push_back((next_adj.node_index(), first_index));
    coords[next_adj.node_index()] = (0, 1);

    // The remaining adjacent node must be at -X
    let last_adj = adjacent.pop().unwrap();
    queue.push_back((last_adj.node_index(), first_index));
    coords[last_adj.node_index()] = (0, -1);

    assert!(adjacent.is_empty(), "There should be no more adjacent nodes left");

    println!("Queue: {:?}", queue);

    // Let's arbitrarily decide which way we're going
    while let Some((idx, parent)) = queue.pop_front() {
        let coord = coords[idx];
        let mut adjacents = input.get_adjacent(idx);

        // Find the opposite node relative to the parent
        let opposite = adjacents.iter().position(|adj| {
            are_opposite(idx, parent, adj.node_index())
        });

        if let Some(opposite) = opposite {
            let opposite: DistancedPoint = adjacents.remove(opposite);
            if coords[parent].0 == coord.0 {
                // The parent is vertically aligned with the current node, so the opposite node must be horizontally aligned
                if coords[opposite.node_index()] == SENTINEL {
                    queue.push_back((opposite.node_index(), idx));
                    coords[opposite.node_index()] = (coord.0, coord.1 + (coord.1 - coords[parent].1));
                }
            } else if coords[parent].1 == coord.1 {
                // The parent is horizontally aligned with the current node, so the opposite node must be vertically aligned
                if coords[opposite.node_index()] == SENTINEL {
                    queue.push_back((opposite.node_index(), idx));
                    coords[opposite.node_index()] = (coord.0 + (coord.0 - coords[parent].0), coord.1);
                }
            } else {
                panic!("The parent should be aligned with the current node either horizontally or vertically");
            }
        }

        // The remaining two nodes form squares with the points we've already saved in coords
        for point in adjacents {
            if parent == point.node_index() { continue; }
            // ADJ1 + ADJ2 - OPP = CUR
            let adjs = input.get_adjacent(point.node_index()).iter().filter(|a| {
                input.get_adjacent(parent).iter().any(|p| p.node_index() == a.node_index())
            }).map(|wp| wp.node_index()).collect::<Vec<_>>();
            if adjs.len() != 2 { panic!("There should be exactly two adjacent nodes that are also adjacent to the parent"); }
            let opp = parent;
            if adjs.iter().any(|pt| coords[*pt] == SENTINEL) {
                queue.push_back((idx, parent));
                break;
            }
            let y = coords[adjs[0]].0 + coords[adjs[1]].0 - coords[opp].0;
            let x = coords[adjs[0]].1 + coords[adjs[1]].1 - coords[opp].1;
            if coords[point.node_index()] == SENTINEL {
                queue.push_back((point.node_index(), idx));
                coords[point.node_index()] = (y, x);
            }
        }
    }

    let p1_coord = coords[input.get_node_index(&known[0].0).unwrap()];
    let p2_coord = coords[input.get_node_index(&known[1].0).unwrap()];
    let p3_coord = coords[input.get_node_index(&known[2].0).unwrap()];

    // At this point, p1 is fixed. Find flip and delta to match p2 and p3
    let start = p1_coord;
    let offset_from_known = |coord: (i32, i32)| {
        (coord.0 - start.0, coord.1 - start.1)
    };
    let apply = |coord: (i32, i32), swap: bool, flip_y: isize, flip_x: isize| {
        let mut pt = offset_from_known(coord);
        if swap {
            pt = (pt.1, pt.0);
        }
        return (pt.0 as isize * flip_y + known[0].1.0 as isize, pt.1 as isize * flip_x + known[0].1.1 as isize);
    };

    for swap in [false, true] {
        for flip_y in [1, -1] {
            for flip_x in [1, -1] {
                let transformed_2 = apply(p2_coord, swap, flip_y, flip_x);
                let transformed_3 = apply(p3_coord, swap, flip_y, flip_x);
                let eq = |a: (i32, i32), b: (isize, isize)| a.0 == b.0 as i32 && a.1 == b.1 as i32;
                if eq(known[1].1, transformed_2) && eq(known[2].1, transformed_3) {
                    let pre_t = coords[input.get_node_index(&want).unwrap()];
                    let m = apply(pre_t, swap, flip_y, flip_x);
                    return format!("{},{}", m.0, m.1);
                }
            }
        }
    }

    panic!("Could not find the right answer");
}