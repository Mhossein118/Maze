use std::fmt::Display;

#[derive(PartialEq,Clone,Debug)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

impl Display for  Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}