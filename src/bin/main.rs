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

    // Replace this with your actual logic, like processing CSVs or integrating into your menu.
    // println!("Supporting data: {}", file_path);
    // match fs::read_dir(&file_path) {
    //     Ok(entries) => {
    //         println!("Files in the folder:");
    //         for entry in entries {
    //             if let Ok(entry) = entry {
    //                 println!("->{}", entry.path().display());
    //             }
    //         }
    //     }
    //     Err(e) => eprintln!("Error reading directory: {}", e),
    // }

    // Check for several specific files and their last modified dates
    let files_to_check = vec!["data.csv", "input.csv", "output.csv", "config.txt"];  // Customize this list as needed
    println!("\nChecking specific files:");
    for file in &files_to_check {
        let full_path = Path::new(&file_path).join(file);
        if full_path.exists() {
            match fs::metadata(&full_path) {
                Ok(metadata) => {
                    if let Ok(modified) = metadata.modified() {
                        let datetime: chrono::DateTime<chrono::Utc> = modified.into();  // Requires chrono crate for formatting
                        println!("  {} exists. Last updated: {}", file, datetime.format("%Y-%m-%d %H:%M:%S UTC"));
                    } else {
                        println!("  {} exists, but could not retrieve last modified time.", file);
                    }
                }
                Err(e) => println!("  {} exists, but error reading metadata: {}", file, e),
            }
        } else {
            println!("  {} does not exist.", file);
        }
    }
}

