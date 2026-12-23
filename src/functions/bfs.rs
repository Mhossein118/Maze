use crate::{functions::get_neighbors, structs::{Cell, Position, Queue}};

pub fn BFS(maze : &Vec<Vec<Cell>>, start : Position, end : Position) -> Option<Vec<Vec<Option<Position>>>>{
    let mut queue:Queue<Position> = Queue::new();
    let mut visited : Vec<Vec<bool>> = vec![vec![false; maze[0].len()]; maze.len()];
    let mut parent : Vec<Vec<Option<Position>>> = vec![vec![None; maze[0].len()]; maze.len()];
    queue.enqueue(start.clone());
    visited[start.row][start.col] = true;

    while !queue.is_empty() {
        let p = queue.dequeue().unwrap();
        if p == end {
            return Some(parent);
        }
        // let r = p.row;
        // let c = p.col;
        
        for cell in get_neighbors(&p, maze.len()) {
            let r = cell.row;
            let c = cell.col;
            match maze[r][c] {
                Cell::Open | Cell::End => {
                    if !visited[r][c] {
                        parent[r][c] = Some(p.clone());
                        visited[r][c] = true;
                        queue.enqueue(cell);
                    }    
                }_=>()
            }
        }
    } 
    None
}
