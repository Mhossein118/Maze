mod structs;
use structs::{Cell,Position,Direction,InputError,Queue};

mod functions;
use functions::{read_line_trimmed,read_maze,BFS};


fn main() {
    let SIZE = 5;

    let mut maze: Vec<Vec<Cell>> = Vec::new();
    let start: Position;
    let end: Position;
    let pos = read_maze(SIZE, &mut maze);
    start = pos.0;
    end = pos.1;
    BFS(&maze, start, end);

}
