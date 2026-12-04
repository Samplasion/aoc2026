use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point { x: isize, y: isize }

impl Point {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn coords(&self) -> (isize, isize) { (self.x, self.y) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Vector2 { x: isize, y: isize }
impl Vector2 {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn as_point(&self) -> Point { Point::new(self.x, self.y) }

    pub fn len_squared(&self) -> isize { self.x * self.x + self.y * self.y }

    pub fn rotated_90deg_cw(&self) -> Vector2 {
        Vector2::new(-self.y, self.x)
    }
}

impl Add<Vector2> for Vector2 {
    type Output = Vector2;

    fn add(self, rhs: Vector2) -> Vector2 {
        Vector2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Add<Vector2> for &Point {
    type Output = Point;

    fn add(self, rhs: Vector2) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl From<&Vector2> for Vector2 {
    fn from(v: &Vector2) -> Self {
        *v
    }
}
