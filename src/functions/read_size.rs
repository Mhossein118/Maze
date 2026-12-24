use crate::structs::InputError;

pub fn read_size() -> Result<i32, InputError>{
    let mut size = String::new();
    std::io::stdin().read_line(&mut size);
    for c in size.trim().chars().enumerate() {
        if c.1<'0' || c.1>'9' {
            return Err(InputError::NotNumber);
        }
    }
    let int = size.trim().parse::<i32>().unwrap();
    if int<5 || int>12 {
        return Err(InputError::OutOfRange);
    }
    Ok(int)
}