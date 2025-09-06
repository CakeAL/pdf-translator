use anyhow::Result;
use lopdf::{Document, Object, StringFormat, dictionary};

use crate::translate::execute_translate;

pub struct Pdf {
    doc: Document,
    // font_path: PathBuf,
    // font_name: String,
}

impl Pdf {
    pub fn new(path: &str) -> Result<Self> {
        let doc = Document::load(path)?;
        Ok(Self { doc })
    }

    pub fn parse_pdf(&mut self) -> Result<()> {
        for (page_num, page_id) in self.doc.get_pages() {
            if let Ok(mut page_text) = self.doc.extract_text(&[page_num]) {
                // 翻译
                page_text = page_text.replace("\n", "");
                page_text = page_text.replace("  ", " ");
                let translated_text = execute_translate(&page_text);
                // println!("Page: {}\n{:?}", page_num, &page_text);
                // println!("Page: {}\n{:?}", page_num, execute_translate(&page_text));

                let mut bytes = vec![];
                bytes.push(254u8);
                bytes.push(255u8);
                bytes.append(
                    &mut translated_text
                        .encode_utf16()
                        .flat_map(u16::to_be_bytes)
                        .collect::<Vec<u8>>(),
                );

                let highlight = dictionary! {
                    "Type" => "Annot",
                    "Subtype" => "Text",
                    "Contents" => Object::String(bytes, StringFormat::Hexadecimal),
                    "CA" => 1,
                    "F" => 4,
                    "P" => page_id,
                    "Rect" => vec![
                        50.into(),  // ll_x
                        680.into(), // ll_y
                        100.into(), // ur_x
                        700.into(), // ur_y
                    ],
                };
                let highlight_id = self.doc.add_object(highlight);
                if let Ok(page) = self.doc.get_object_mut(page_id)
                    && let Object::Dictionary(dict) = page
                {
                    let annots = vec![highlight_id.into()];
                    dict.set("Annots", Object::Array(annots)); // 添加新注释
                }
            }
        }
        let _ = self.doc.save("test.pdf");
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
