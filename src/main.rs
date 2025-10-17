mod templates;
mod functions;

use std::env;
use functions::create_component_files;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => {
            match create_component_files(&args[1]) {
                Ok(_) => println!("Component files created successfully"),
                Err(e) => eprintln!("Error creating component files: {}", e),
            }
        }
        _ => {
            eprintln!("Usage: {}. Component not created", args[0]);
            std::process::exit(1);
        }
    }

}

