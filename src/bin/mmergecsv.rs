use polars::prelude::*;
use chrono::{Local, Duration};
use std::env;

fn main() -> PolarsResult<()> {
    // Read CLI arguments
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "Usage: {} <input1.csv> <input2.csv> [more inputs...] <output.csv>",
            args[0]
        );
        std::process::exit(1);
    }

    // All input files except last
    let input_files = &args[1..args.len() - 1];
    // Last argument is the output file
    let output_file = &args[args.len() - 1];

    let start = Local::now();
    println!("Merging {} files into {}", input_files.len(), output_file);

    // Build lazy frames from all input files
    let mut lazy_frames: Vec<LazyFrame> = Vec::new();

    for input in input_files {
        println!("-> Loading {}", input);
        let lf = LazyCsvReader::new(input)
            .with_infer_schema_length(Some(100_000))
            .with_has_header(true)
            .finish()?;
        lazy_frames.push(lf);
    }

    // Concatenate all lazy frames
    let mut df = concat(&lazy_frames, UnionArgs::default())?.collect()?;

    // Remove duplicates across all columns
    df = df.unique::<&[&str], ()>(
        None,                         // consider all columns
        UniqueKeepStrategy::First,    // keep first occurrence
        None,
    )?;

    // Write output file
    let mut file = std::fs::File::create(output_file)?;
    CsvWriter::new(&mut file)
        .include_header(true)
        .finish(&mut df)?;

    // Timing info
    let end = Local::now();
    let delta: Duration = end - start;

    println!(
        "Done! {} files merged into {}. Time taken: {}.{:03} sec",
        input_files.len(),
        output_file,
        delta.num_seconds(),
        delta.num_milliseconds() % 1000
    );

    Ok(())
}
