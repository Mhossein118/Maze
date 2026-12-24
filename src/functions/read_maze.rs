use std::io::{self, Write};

use crate::structs::{Cell,InputError,Position};
use crate::read_line_trimmed;

pub fn read_maze(size: i32, maze: &mut Vec<Vec<Cell>>) -> (Position, Position) {
    let mut i=1;
    let mut start: Option<Position> = None;
    let mut end: Option<Position> = None;
    'w: while i<=size {
        let mut row: Vec<Cell>;
        print!("Enter the row {} of the maze({} characters ,only '.'=> open , '#'=> wall , 'S'=> start , 'E' => end): ", i,size);
        io::stdout().flush().unwrap();
        match read_line_trimmed(size) {
            Ok(r) => row = r,
            Err(InputError::InvalidChar) => {println!("Invalid character entered, please try again."); continue;}
            Err(InputError::WrongLength) => {println!("Invalid length entered, please try again."); continue;}
            _=> continue,
        }

        for (col,cell) in row.iter().enumerate()  {
            match cell {
                Cell::Start =>{
                    match start {
                        None => start = Some(Position { row: (i-1) as usize, col: col }),
                        Some(_) => {println!("Start cell already defined, please try again."); continue 'w;}
                        }
                }Cell::End =>{
                    match end {
                        None => end = Some(Position { row: (i-1) as usize, col : col }),
                        Some(_) => {println!("End cell already defined, please try again."); continue 'w;}
                        }
                }_=>()
            }
        }
        maze.push(row);
        i+=1;
    }
    
    if let None = start {
        println!("Start cell not defined, please try again.");
        maze.clear();
        return read_maze(size, maze);
    }
    if let None = end {
        println!("End cell not defined, please try again.");
        maze.clear();
        return read_maze(size, maze);
    }
    (start.unwrap(), end.unwrap())

}
