pub mod geometry;
pub mod graphs;

use dashmap::DashMap;
use crate::utils::geometry::Point;

/// Parse a grid of characters into a DashMap.
///
/// Use the [filter] function to compact, e.g., blank spaces.
pub fn parse_grid<F>(grid: &str, filter: F) -> DashMap<Point, char>
where F: Fn(char) -> bool
{
    let grid = grid.lines();
    let grid_map = DashMap::new();
    for (y, line) in grid.enumerate() {
        for (x, c) in line.chars().enumerate() {
            if filter(c) {
                grid_map.insert(Point::new(x as isize, y as isize), c);
            }
        }
    }
    grid_map
}

/// Parse a grid of characters into a 2D [Vec].
pub fn parse_grid_2d(grid: &str) -> Vec<Vec<char>> {
    grid.lines().map(|line| line.chars().collect()).collect()
}