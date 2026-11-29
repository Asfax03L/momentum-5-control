fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("Fichier de vecteurs requis.")?;
    let text = std::fs::read_to_string(path)?;
    println!("{}", momentum_web::compare_vectors(&text)?);
    Ok(())
}
