use std::env;

use anyhow::anyhow;

use crate::pdf::Pdf;

mod pdf;
mod translate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    translate::start_translator()?;
    let path = args.last().ok_or(anyhow!("No path provided"))?;
    let mut pdf = Pdf::new(path)?;
    pdf.parse_pdf()?;
    Ok(())
}
