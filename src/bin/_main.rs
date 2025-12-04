
use std::env;
use std::process;
use polars::prelude::*;
use chrono::Local;
use chrono::Duration;

pub fn process_csv() -> PolarsResult<()> {
    /* let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file path>", args[0]);
        process::exit(1);
    }

    let file_path = &args[1]; */
    let start = Local::now();
    println!("Processing file {}, at {}", file_path, Local::now());

    let df = LazyCsvReader::new(file_path)
        .with_infer_schema_length(Some(100000))
        .with_has_header(true)
        .finish()?
        .collect()?;
/*
    let df = CsvReader::from_path(file_path)?
        .infer_schema(Some(100000))
        .has_header(true)
        .finish()?; */

    let pbin = df 
        .clone()
        .lazy()
        .with_columns(&[
            col("New_XL_ID").alias("final_pair"),
            col("Site_ID").alias("Pair_ID"),
        ])
        .select(&[
            col("Pair_ID"),
            col("final_pair"),
            col("mocn_status"),
            col("CLuster_Name"),
        ]) 
        .collect()?;
    
    let df = df
        .clone()
        .lazy()
        .with_columns([
            col("New_XL_ID").alias("LTE NAME"),
            col("CLuster_Name").alias("Cluster Name"),
            when(col("Pair_ID").is_null().or(col("Pair_ID").eq(lit("Unpaired"))).or(col("Pair_ID").eq(lit("Non-macro"))))
            .then(col("Site_ID"))
            .otherwise(col("Pair_ID"))
            .alias("Pair_ID"),
        ])
        .join(pbin.lazy(), [col("Pair_ID")], [col("Pair_ID")], JoinArgs::new(JoinType::Left))
        .with_columns([
            col("mocn_status").alias("mocn_status_left"),
            when(
                col("LTE NAME").neq(col("final_pair"))
                .and(col("mocn_status_right").str().strip_chars(lit(" ")).neq(lit("MOCN Done")))
                .and(col("mocn_status_right").str().strip_chars(lit(" ")).neq(lit("Drop Site")))
                .and(col("mocn_status").str().strip_chars(lit(" ")).neq(lit("MOCN Done")))
                .and(col("mocn_status").str().strip_chars(lit(" ")).neq(lit("Drop Site")))
                )
            .then(
                concat_str([
                   col("mocn_status"), lit(" "), col("mocn_status_right"), 
                ], " ", false,)
                )
            .otherwise(col("mocn_status"))
            .alias("mocn_status")
        ])
        .select([
            col("LTE NAME"),
            col("final_pair"),
            col("mocn_status"),
            col("mocn_status_left"),
            col("mocn_status_right"),
            col("Keep_Drop"),
            col("Cluster Name"),
        ])
        .collect()?;

    println!("{}", df.head(Some(2)));
    println!("{:?}", df.schema());
    println!("{:?}", df);
    let end = Local::now();
    let delta: Duration = end - start;
    println!("finishing process file {} at {}.{:3}", file_path, delta.num_seconds(), delta.num_milliseconds());

    Ok(())
}
