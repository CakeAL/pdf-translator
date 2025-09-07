use std::path::PathBuf;

use anyhow::{Result, anyhow};
use lopdf::{Document, Object, StringFormat, dictionary};

use crate::translate::execute_translate;

pub struct Pdf {
    doc: Document,
    path: PathBuf,
}

impl Pdf {
    pub fn new(path: &str) -> Result<Self> {
        let path = PathBuf::from(path);
        let doc = Document::load(&path)?;
        Ok(Self { doc, path })
    }

    pub fn parse_pdf(&mut self) -> Result<()> {
        let total_pages = self.doc.get_pages().len();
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
            print!(
                "\rPage {} has been translated. {:.2}% finished......",
                page_num,
                page_num as f32 / total_pages as f32 * 100.0
            );
        }
        println!();
        let new_pdf_name = format!(
            "{}-zh.pdf",
            self.path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
        );
        let new_pdf_path = self
            .path
            .parent()
            .ok_or(anyhow!("Failed to get parent directory"))?
            .join(new_pdf_name);
        let _ = self.doc.save(new_pdf_path);
        println!("Done!");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pdf() {
        let mut pdf = Pdf::new("/Users/cakeal/Downloads/TestPDF1.pdf").unwrap();
        dbg!(pdf.parse_pdf().unwrap());
    }
}
