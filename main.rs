
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path
// use csv::ReaderBuilder;

fn main() -> io::Result<()> {

    let file_path = r"D:\XLSmart\PAC\Geo\Antenna.csv"
    let file = File::open(file_path)?;
    let reader = io::BufRead::new(file);

    println!("{}", reader);
    // println!("-- First 5 Rows --");
    // for (i, line) in reader.lines().enumerate() {
    //     let line = line?;
    //     println!("{}", line);
    //     if i >= 4 {
    //         break;
    //     }
    // }

    Ok(())
}

// fn main() -> Result<(), Box<dyn Error>> {
//     let file = r"D:\XLSmart\PAC\Geo\Antenna.csv";
//     let mut reader = ReaderBuilder::new()
//                      .has_readers(true)
//                      .from_path(file)?;
//     let headers = reader.headers()?;
//     println!("Header: {:?}", headers);
//     println!("--- First 5 Rows ---");
//     for (i, result) in reader.records().enumerate(){
//         let record = result?;
//         println!("{:?}", record);
//         if i >=4 {
//             break;
//         }
//     }

//     Ok(())
// }