use crate::structs::{Direction,Position};


pub fn path_to_move(parents_vec: Vec<Vec<Option<Position>>>, start: Position, end: Position) -> (Vec<Direction>,Vec<Position>){
    let mut path:Vec<Direction> = Vec::new();
    let mut cells: Vec<Position> = Vec::new();
    let mut current_pos =  &end;
    loop {
        cells.push(current_pos.clone());
        match &parents_vec[current_pos.row][current_pos.col] {
            Some(parent) => {
                // let parent = p.clone();
                if current_pos.row != parent.row {
                    if current_pos.row < parent.row {
                        path.push(Direction::Up);
                    }else {
                        path.push(Direction::Down);
                    }
                }else {
                    if current_pos.col < parent.col {
                        path.push(Direction::Left);
                    }else {
                        path.push(Direction::Right);
                    }
                }
                current_pos = parent;
            }
            None => break,
        } 
    
    }
    path.reverse();
    cells.reverse();
    (path,cells)
}