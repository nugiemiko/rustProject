use polars::prelude::*;
use chrono::{Local, Duration};
use std::env;

fn main() -> PolarsResult<()> {
    // Read CLI arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: {} <input1.csv> <input2.csv> <output.csv>", args[0]);
        std::process::exit(1);
    }

    let input1 = &args[1];
    let input2 = &args[2];
    let output = &args[3];

    let start = Local::now();
    println!(
        "Appending {} and {} into {} at {}",
        input1, input2, output, start
    );

    // Read first CSV
    let df1 = LazyCsvReader::new(input1)
        .with_infer_schema_length(Some(100000))
        .with_has_header(true)
        .finish()?
        .collect()?;

    // Read second CSV
    let df2 = LazyCsvReader::new(input2)
        .with_infer_schema_length(Some(100000))
        .with_has_header(true)
        .finish()?
        .collect()?;

    // Concatenate vertically (append rows)
    let mut df_appended = concat(&[df1.lazy(), df2.lazy()], UnionArgs::default())?
        .collect()?;

// Remove duplicate rows (across all columns)
df_appended = df_appended.unique::<&[&str], ()>(
    None,                         // No subset = consider all columns
    UniqueKeepStrategy::First,    // Keep first occurrence
    None,                         // No special ordering
)?;

    // Write output CSV
    let mut file = std::fs::File::create(output)?;
    CsvWriter::new(&mut file)
        .include_header(true)
        .finish(&mut df_appended)?;

    // Print timing
    let end = Local::now();
    let delta: Duration = end - start;

    println!(
        "Successfully appended and deduplicated files. Output written to {}. Time taken: {}.{:03} seconds",
        output,
        delta.num_seconds(),
        delta.num_milliseconds() % 1000
    );

    Ok(())
}
