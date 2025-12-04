
use std::env;
use std::process;
use polars::prelude::*;

fn main() -> PolarsResult<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file path>", args[0]);
        process::exit(1);
    }

    let file_path = &args[1];
    println!("Processing file {}", file_path);

    let lazy_df = LazyCsvReader::new(file_path)
        .with_infer_schema_length(Some(100000))
        .has_header(true)
        .finish()?;

    let df = lazy_df.collect()?;

    println!("{}", df.head(Some(2)));
    println!("{:?}", df.schema());
    println!("{:?}", df.get_column_names());
    println!("file path: {}", file_path);

    Ok(())
}

/*
fn main() {
    let doesnt_print = ();
    println!("This will not print: {:}", doesnt_print); // ⚠️
} */
                                                       //
/* fn times_two(number: i32) -> i32 {
    number * 2
}

fn main() {
    // Pretending we are using Rust without shadowing
    let final_number = {
        let y = 10;
        let x = 9; // x starts at 9
        let x_twice = times_two(x); // second name for x
        let x_twice_and_y = x_twice + y; // third name for x!
        x_twice_and_y // too bad we didn't have shadowing - we could have just used x
    };
    println!("The number is now: {}", final_number)
}
*/
/*
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;

fn main() -> io::Result<()> {

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }

    let file_path = &args[1];
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    for line_result in reader.lines() {
        let line = line_result?;     // unwrap line or return error
        let fields: Vec<&str> = line.split(',').collect();  // split CSV by commas
        println!("{:?}", fields);    // print vector of fields
    }

    Ok(())
} */

/*
use std::error::Error;
use std::path::Path;
use csv::ReaderBuilder;

fn main() -> Result<(), Box<dyn Error>> {
    let file = r"D:\XLSmart\PAC\Geo\Antenna.csv";
    let mut reader = ReaderBuilder::new()
                     .has_readers(true)
                     .from_path(file)?;
    let headers = reader.headers()?;
    println!("Header: {:?}", headers);
    println!("--- First 5 Rows ---");
    for (i, result) in reader.records().enumerate(){
        let record = result?;
        println!("{:?}", record);
        if i >=4 {
            break;
        }
    }

    Ok(())
} */
