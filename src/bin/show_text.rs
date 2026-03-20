use std::path::Path;
use lemantiq::pdf_extract::PdfExtractor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("documents/example.pdf");
    
    let extractor = PdfExtractor::new()?;
    let extraction = extractor.extract(path)?;

    for segment in extraction.segments {
        println!("=== Page {} ===", segment.page);
        println!("{}", segment.text);
        println!();
    }

    Ok(())
}