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
    match day.trim() {
        "1" => { dayone::dayone(in_file); },
        _ => { println!("No day found"); },
    }
}
