// PAC Dashboard

use std::io::{self, Write};
use std::path::Path;
use std::fs;  // Added for file operations (e.g., reading the directory)

fn main() {

    #[allow(unused_variables)]
    let file_path = loop {
        print!("Enter the project folder (or 'q' to quit): ");
        io::stdout().flush().unwrap(); // make sure prompt is printed

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim(); // remove whitespace and newline

        if input == "q" {
            println!("Quitting...");
            std::process::exit(0);  // Exit gracefully
        }

        if Path::new(input).exists() {
            break input.to_string(); // valid path, exit loop
        } else {
            eprintln!("Path '{}' does not exist. Please try again.", input);
        }
    };

    // Example: Do something with the valid file_path (e.g., list files in the folder)
    // Replace this with your actual logic, like processing CSVs or integrating into your menu.
    println!("Selected folder: {}", file_path);
    match fs::read_dir(&file_path) {
        Ok(entries) => {
            println!("Files in the folder:");
            for entry in entries {
                if let Ok(entry) = entry {
                    println!("->{}", entry.path().display());
                }
            }
        }
        Err(e) => eprintln!("Error reading directory: {}", e),
    }
}

