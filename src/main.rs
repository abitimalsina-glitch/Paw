use std::env::args;
use std::fs;

fn read_file(file_name: &str) {
    match fs::read_to_string(file_name) {
    Ok(content) => println!("{}", content),
    Err(e) => eprintln!("paw: cannot read '{}': {}", file_name, e),
    }
}

fn main() {
    arguments();
}

fn arguments() {
    let arguments: Vec<String> = args().collect();

    match arguments.get(1) {
        Some(file_name) => read_file(file_name),
        None => eprintln!("Usage: paw <filename>"),
    }
}
