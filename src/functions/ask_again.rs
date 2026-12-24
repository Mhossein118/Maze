use std::io;
pub fn ask_again() -> bool {
    print!("run again? (y/n): ");
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input);
        match input.trim() {
            "y" => return true,
            "n" => return false,
            _ => {
                println!("please enter y or n");
                 continue;
                }
        }
    }
}