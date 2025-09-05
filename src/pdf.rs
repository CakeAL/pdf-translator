use anyhow::Result;
use lopdf::{Document, Object};

use crate::translate::execute_translate;

pub struct Pdf(Document);

impl Pdf {
    pub fn new(path: &str) -> Result<Self> {
        let document = Document::load(path)?;
        Ok(Self(document))
    }

    pub fn parse_pdf(&mut self) -> Result<()> {
        for (page_num, page_id) in self.0.get_pages() {
            if let Ok(mut page_text) = self.0.extract_text(&[page_num]) {
                // 翻译
                page_text = page_text.replace("\n", "");
                page_text = page_text.replace("  ", " ");
                let translated_text = execute_translate(&page_text);
                // println!("Page: {}\n{:?}", page_num, &page_text);
                // println!("Page: {}\n{:?}", page_num, execute_translate(&page_text));
                // 页面拓宽
                let page_obj = self.0.get_object_mut(page_id)?;
                if let Object::Dictionary(dict) = page_obj {
                    if let Ok(Object::Array(arr)) = dict.get_mut(b"MediaBox") {
                        if let Some(Object::Real(width)) = arr.get_mut(2) {
                            println!("MediaBox {width}");
                            *width *= 1.5;
                        } else if let Some(Object::Integer(width)) = arr.get_mut(2) {
                            *width = (*width as f64 * 1.5) as i64;
                        }
                        if let Ok(Object::Array(arr)) = dict.get_mut(b"CropBox") {
                            if let Some(Object::Real(width)) = arr.get_mut(2) {
                                *width *= 1.5;
                            } else if let Some(Object::Integer(width)) = arr.get_mut(2) {
                                *width = (*width as f64 * 1.5) as i64;
                            }
                        }
                    }
                }
                let _ = self.0.save("test.pdf");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pdf() {
        let mut pdf = Pdf::new("/Users/cakeal/Downloads/TestPDF.pdf").unwrap();
        dbg!(pdf.parse_pdf().unwrap());
    }
}
