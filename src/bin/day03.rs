use dashmap::DashMap;
use aoc2026::Harness;
use aoc2026::utils::geometry::{Point, Vector2};
use aoc2026::utils::parse_grid;

struct Day3Input {
    grid: DashMap<Point, char>,
    width: usize,
    height: usize,
}

impl Day3Input {
    fn has_at(self: &Day3Input, x: isize, y: isize) -> bool {
        self.grid.get(&Point::new(x, y)).is_some()
    }
    fn has_at_point(self: &Day3Input, point: &Point) -> bool {
        self.grid.get(point).is_some()
    }
}

impl Clone for Day3Input {
    fn clone(&self) -> Self {
        Self {
            grid: self.grid.clone(),
            width: self.width,
            height: self.height,
        }
    }
}

fn main() {
    let harness = Harness::new(
        3,
        parser,
        part1,
        part2,
    );

    harness.run(include_str!("../../inputs/day03.txt").to_string());
    // harness.run(include_str!("../tests/day03/1.txt").to_string());
}

fn parser(input: String) -> Day3Input {
    Day3Input {
        grid: parse_grid(&input, |char| char == '#'),
        width: input.lines().next().unwrap().len(),
        height: input.lines().count(),
    }
}

fn part1(input: Day3Input) -> u32 {
    let mut count = 0;

    let smallest_dimension = input.width.min(input.height) as isize;
    for top_left_corner in input.grid.iter() {
        let (x, y) = top_left_corner.key().coords();

        for i in 1..smallest_dimension {
            if input.has_at(x + i, y) &&
                input.has_at(x, y + i) &&
                input.has_at(x + i, y + i) {
                count += 1;
            }
        }
    }

    count
}

fn part2(input: Day3Input) -> u32 {
    let mut count = 0;

    let smallest_dimension = input.width.min(input.height) as isize;
    for top_left_corner in input.grid.iter() {
        let top_left_corner = top_left_corner.key();
        let (x, y) = top_left_corner.coords();

        for i in 1..smallest_dimension {
            for rotation in all_rotation_vectors(i) {
                let h = rotation;
                let v = h.rotated_90deg_cw();
                let d = h + v;

                if [h, v, d].iter().map(|vec| top_left_corner + vec.clone()).all(|point| input.has_at_point(&point)) {
                    count += 1;
                }
            }
        }
    }

    count
}

/// Returns all rotation vectors of length `length` in the fourth quadrant (+X, -Y).
fn all_rotation_vectors(length: isize) -> Vec<Vector2> {
    let mut v = vec![];
    for i in 0..length {
        v.push(Vector2::new(length-i, i));
    }
    v
}