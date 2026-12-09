use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

// deliberately not giving them a name, because it could be several things: (x, y), (row, column),
// etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct P2(pub i32, pub i32);

impl P2 {
    pub fn taxicab_neighbours(&self) -> [P2; 4] {
        [
            P2(self.0 - 1, self.1),
            P2(self.0 + 1, self.1),
            P2(self.0, self.1 - 1),
            P2(self.0, self.1 + 1),
        ]
    }
}

impl Add for P2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for P2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul<i32> for P2 {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self(self.0 * rhs, self.1 * rhs)
    }
}

impl Div<i32> for P2 {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self(self.0 / rhs, self.1 / rhs)
    }
}

impl From<(i32, i32)> for P2 {
    fn from(value: (i32, i32)) -> Self {
        Self(value.0, value.1)
    }
}

impl Display for P2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "({}, {})", self.0, self.1)
    }
}
