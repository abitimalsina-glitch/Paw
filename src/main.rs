use std::io;
use std::fs;

fn read_file(file_name: &str) {
    match fs::read_to_string(file_name.trim()) {
    Ok(content) => println!("{}", content),
    Err(e) => eprintln!("paw: {}", e),
    }
}

fn main() {
    user_input();
}

fn user_input() {
    println!("");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to readline");

    read_file(&input);
}
