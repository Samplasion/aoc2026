use std::num::{NonZero, NonZeroIsize};
use dashmap::DashMap;
use aoc2026::Harness;
use aoc2026::utils::geometry::{Point, Vector2};
use aoc2026::utils::parse_grid_2d;

struct Day3Input {
    grid: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl Day3Input {
    fn has_at(self: &Day3Input, x: isize, y: isize) -> bool {
        (0..self.width).contains(&(x as usize)) && (0..self.height).contains(&(y as usize)) && self.grid[y as usize][x as usize] == '#'
    }
    fn has_at_point(self: &Day3Input, point: &Point) -> bool {
        let (x, y) = point.coords();
        self.has_at(x, y)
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

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        3,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day03.txt").to_string());

    Ok(())
}

fn parser(input: String) -> Day3Input {
    Day3Input {
        grid: parse_grid_2d(&input),
        width: input.lines().next().unwrap().len(),
        height: input.lines().count(),
    }
}

fn part1(input: Day3Input) -> u32 {
    check(
        &input,
        |len| [Vector2::new(len.into(), 0)]
    )
}

fn part2<'a>(input: Day3Input) -> u32 {
    // Precompute rotation vectors
    let mut vectors = vec![];
    for i in 1..input.width.min(input.height) as isize {
        for j in 0..i {
            vectors.push(Vector2::new(i-j, j));
        }
    }

    // Uses the fact that the size of the set of vectors with length L (90-deg excluded) is L.
    let generator = |len| {
        let start: isize = (Into::<isize>::into(len)-1) * (Into::<isize>::into(len)) / 2;
        let end: isize = start + Into::<isize>::into(len);
        return &vectors[start as usize..end as usize];
    };

    check(
        &input,
        generator
    )
}

fn check<'a, F, T>(input: &Day3Input, generator: F) -> u32
    where F: Fn(NonZero<isize>) -> T,
      T: IntoIterator,
      T::Item: Into<Vector2>
{
    let mut count = 0;

    let smallest_dimension = input.width.min(input.height) as isize;
    let trees = input.grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)|
            row.iter().enumerate().filter_map(move |(x, c)| if *c == '#' { Some((x as isize, y as isize)) } else { None })
        );
    for top_left_corner in trees {
        let top_left_corner = Vector2::new(top_left_corner.0, top_left_corner.1);
        for i in 1..smallest_dimension {
            for rotation in generator(NonZeroIsize::new(i).unwrap()) {
                let h = Into::<Vector2>::into(rotation);
                let v = h.rotated_90deg_cw();
                let d = h + v;

                if [h, v, d].iter().map(|vec| top_left_corner + *vec).all(|point| input.has_at_point(&point.as_point())) {
                    count += 1;
                }
            }
        }
    }

    count
}