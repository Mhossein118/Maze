use std::io;
use crate::structs::{errors,cell::Cell};
pub fn read_line_trimmed(size : i32) -> Result<Vec<Cell>,errors::InputError> {
    let mut line = String::new();
    io::stdin().read_line( &mut line);
    let trimmed_line = line.trim().to_string();
    if trimmed_line.chars().count() as i32 > size || size > trimmed_line.chars().count() as i32 {
        return Err(errors::InputError::WrongLength);
    }
    for c in trimmed_line.chars().enumerate() {
        if c.1 != '.' && c.1 != '#' && c.1 != 'S' && c.1 != 'E' {
            return Err(errors::InputError::InvalidChar);
        }
    }
    let mut row : Vec<Cell> = Vec::new();
    for c in trimmed_line.char_indices()  {
        if c.1 == '.' {
            row.push(Cell::Open);
        }else if c.1 == '#' {
            row.push(Cell::Wall);
        }else if c.1 == 'S' {
            row.push(Cell::Start);
        }else{
            row.push(Cell::End);
        }
    }
    Ok(row) 
}