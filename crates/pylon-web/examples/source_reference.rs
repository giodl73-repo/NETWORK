fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("Pass a source query JSON file")?;
    let query = std::fs::read_to_string(path)?;
    println!("{}", pylon_web::historical_source::evaluate(&query)?);
    Ok(())
}
