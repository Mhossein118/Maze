mod structs;
use std::arch::x86_64;

use structs::{Cell,Position,Direction,InputError,Queue};

mod functions;
use functions::{read_line_trimmed,read_maze,BFS,path_to_move};


fn main() {
    let SIZE = 5;

    let mut maze: Vec<Vec<Cell>> = Vec::new();
    let mut moves: Vec<Direction>;
    let mut path: Vec<Position>;
    let start: Position;
    let end: Position;
    let pos = read_maze(SIZE, &mut maze);
    start = pos.0;
    end = pos.1;
    match BFS(&maze, start.clone(), end.clone()) {
        Some(p) => {
            (moves,path)= path_to_move(p,start,end);
            println!("Moves count: {}", moves.len());
            
            print!("Moves: ");
            for x in moves {print!("{} ", x);}
            
            print!("\nPath: ");
            for x in path {
                print!("{}" ,x)
            }
        }
        None => println!("No path found")
    }

    

}
