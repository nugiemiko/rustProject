use std::collections::BTreeMap;
use std::io::{self, Write};

fn main() {
    // Define the menu as a HashMap for easy lookup
    let menu: BTreeMap <char, &str> = [
        ('A', "File Organizer: Sorts files in the current directory by type."),
        ('B', "Disk Usage Analyzer: Shows disk space usage for folders."),
        ('C', "Text Searcher: Searches for a string in files recursively."),
        ('D', "Backup Creator: Creates a zip backup of a specified directory."),
        ('E', "Password Generator: Generates a secure random password."),
        ('F', "Network Pinger: Pings a host and reports latency."),
        ('G', "Log Viewer: Displays the last 100 lines of a log file."),
        ('H', "Image Resizer: Resizes images in a folder to a given size."),
        ('I', "CSV Processor: Sorts and filters a CSV file."),
        ('J', "System Info: Displays basic system information (OS, CPU, RAM)."),
    ]
    .into_iter()
    // .cloned()
    .collect();

    println!("CLI Tools Menu");
    println!("==============");
    for (key, desc) in &menu {
        println!("{}. {}", key, desc);
    }
    print!("\nEnter your selection (e.g., A,C,D-J): ");
    io::stdout().flush().unwrap();

    // Read user input
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let selection = input.trim();

    if selection.is_empty() {
        println!("No selection made. Exiting.");
        return;
    }

    // Parse the selection
    match parse_selection(selection) {
        Ok(chosen) => {
            // Validate chosen options
            let mut invalid = Vec::new();
            for &opt in &chosen {
                if !menu.contains_key(&opt) {
                    invalid.push(opt);
                }
            }
            if !invalid.is_empty() {
                println!("Invalid options: {}. Please choose from A-J.", invalid.iter().collect::<String>());
                return;
            }

            // Simulate execution
            println!("\nExecuting tools: {}", chosen.iter().collect::<String>());
            for &opt in &chosen {
                println!("Running {}: {}", opt, menu[&opt]);
                println!("  [Simulated] Tool {} completed successfully.\n", opt);
            }
        }
        Err(e) => {
            println!("Error parsing selection: {}. Try something like 'A,C,D-J'.", e);
        }
    }
}

// Parses input like "A,C,D-J" into a sorted Vec of chars
fn parse_selection(selection: &str) -> Result<Vec<char>, String> {
    let mut options = std::collections::HashSet::new();
    let parts: Vec<&str> = selection.split(',').map(|s| s.trim()).collect();

    for part in parts {
        if part.contains('-') {
            let range: Vec<&str> = part.split('-').collect();
            if range.len() != 2 {
                return Err("Invalid range format".to_string());
            }
            let start = range[0].chars().next().ok_or("Invalid start of range")?;
            let end = range[1].chars().next().ok_or("Invalid end of range")?;
            if start < 'A' || start > 'J' || end < 'A' || end > 'J' || start > end {
                return Err("Range out of bounds or invalid".to_string());
            }
            for c in start..=end {
                options.insert(c);
            }
        } else {
            let c = part.chars().next().ok_or("Invalid option")?;
            if c < 'A' || c > 'J' {
                return Err("Option out of bounds".to_string());
            }
            options.insert(c);
        }
    }

    let mut result: Vec<char> = options.into_iter().collect();
    result.sort();
    Ok(result)
}
