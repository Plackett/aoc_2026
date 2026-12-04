use std::io;
mod dayone;

fn main() {
    println!("Enter day # ");
    let mut day = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut day);
    let mut in_file = String::new();
    println!("Enter filename for input: ");
    stdin.read_line(&mut in_file);
    let input = std::fs::read_to_string(in_file);
    match day.as_str() {
        "1" => { dayone::dayone(input.unwrap()); },
        _ => { println!("No day found"); },
    }
}
