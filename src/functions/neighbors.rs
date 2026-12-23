use crate::structs::Position;

pub fn get_neighbors(pos: &Position, size : usize) -> Vec<Position> {
    let mut neighbors = Vec::new();
    
    if pos.row as i32 - 1 >= 0 {
        neighbors.push(Position {
            row: pos.row - 1,
            col: pos.col,
        });
    }
    if pos.row +1 < size {
        neighbors.push(Position {
            row: pos.row + 1,
            col: pos.col,
        })
    }
    if pos.col as i32 -1 >= 0 {
        neighbors.push(Position {
            row: pos.row,
            col: pos.col - 1,
        })
    }
    if pos.col + 1 < size {
        neighbors.push(Position {
            row: pos.row,
            col: pos.col + 1,
        })
    }

    neighbors

}