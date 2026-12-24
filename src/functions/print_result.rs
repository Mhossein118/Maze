use crate::structs::{Direction, Position};

pub fn print_result(directions: &Vec<Direction>, cells: &Vec<Position>){
    println!("Moves count: {}", directions.len());
            
    print!("Moves: ");
    for x in directions {print!("{} ", x);}
    
    print!("\nPath: ");
    for x in cells {
        print!("{}" ,x)
    }
    println!();
}