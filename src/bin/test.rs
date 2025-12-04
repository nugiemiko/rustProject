
fn return_str() -> String {
    let country = String::from("Test");
    // let country_ref = &country;
    country
}

fn main() {
    let country = return_str();
    println!("{}", country);
}