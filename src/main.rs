use std::env::args;
use std::fs;

fn read_file(file_name: &str) {
    match fs::read_to_string(file_name) {
    Ok(content) => println!("{}\n{}", file_name, content),
    Err(e) => eprintln!("paw: cannot read '{}': {}", file_name, e),
    }
}

fn main() {
    arguments();
}

fn arguments() {
    let arguments: Vec<String> = args().collect();

    if arguments.len() < 2 {
        eprintln!("Usage: paw <filename> [filename...]");
        return;
    }

    for argument in arguments.iter().skip(1) {
        read_file(argument.as_str());
    }

}
