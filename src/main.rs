mod structs;

use structs::{Cell,Position,Direction};

mod functions;
use functions::{read_line_trimmed,read_maze,BFS,path_to_move,print_result,ask_again,read_size};

use crate::structs::InputError;


fn main() {
    let mut SIZE:i32;

    loop {
        println!("Enter the size of the maze(5-12): ");
        loop {
            match read_size() {
                Err(e) => match e {
                    InputError::NotNumber => println!("Please enter a number"),
                    InputError::OutOfRange => println!("Please enter a number between 5 and 12"),
                    _=>()
                }Ok(n) => {SIZE = n;
                    break;}
            }    
        }


        let mut maze: Vec<Vec<Cell>> = Vec::new();
        let moves: Vec<Direction>;
        let path: Vec<Position>;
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
