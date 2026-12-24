mod structs;
use std::arch::x86_64;

use structs::{Cell,Position,Direction,InputError,Queue};

mod functions;
use functions::{read_line_trimmed,read_maze,BFS,path_to_move,print_result,ask_again};


fn main() {
    let SIZE = 7;

    loop {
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
                print_result(&moves, &path);
            }
            None => println!("No path found")
        }
        match ask_again() {
            true => continue,
            false => {
                print!("Googbye!");
                break
            }
        }
    }

    

}
