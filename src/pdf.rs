use std::fs::{self, File};

use anyhow::Result;
use lopdf::Document;

pub struct Pdf(Document);

impl Pdf {
    pub fn new(path: &str) -> Result<Self> {
        let document = Document::load(path)?;
        Ok(Self(document))
    }

    pub fn parse_pdf(&self) -> Result<String> {
        let mut text = String::new();

        // 遍历所有页面
        for (page_num, _) in self.0.get_pages() {
            if let Ok(page_text) = self.0.extract_text(&[page_num]) {
                println!("Page: {}\n{:?}", page_num, page_text);
                // text.push_str(&page_text);
            }
        }

        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pdf() {
        let pdf = Pdf::new("/Users/cakeal/Downloads/TestPDF.pdf").unwrap();
        dbg!(pdf.parse_pdf().unwrap());
    }
}
