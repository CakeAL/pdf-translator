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
        // let font_path = PathBuf::from(font_path);
        // let font_name = font_path
        //     .file_stem()
        //     .and_then(|name| name.to_str())
        //     .unwrap_or("FontName")
        //     .to_owned();
        Ok(Self {
            doc,
            // font_path,
            // font_name,
        })
    }

    pub fn parse_pdf(&mut self) -> Result<()> {
        // 嵌入字体资源
        // let font_id = self.embed_font()?;
        for (page_num, page_id) in self.doc.get_pages() {
            if let Ok(mut page_text) = self.doc.extract_text(&[page_num]) {
                // 翻译
                page_text = page_text.replace("\n", "");
                page_text = page_text.replace("  ", " ");
                let translated_text = execute_translate(&page_text);
                // println!("Page: {}\n{:?}", page_num, &page_text);
                // println!("Page: {}\n{:?}", page_num, execute_translate(&page_text));

                // 页面拓宽
                // let page_obj = self.doc.get_object_mut(page_id)?;
                // let mut text_start_width = 0.0;
                // if let Object::Dictionary(dict) = page_obj {
                //     let mut width_index = 2;
                //     // 如果该页面被旋转90度或者270度，则width_index为3（实际上是更改height）
                //     if let Ok(Object::Integer(rotation)) = dict.get(b"Rotate") {
                //         if *rotation == 90 || *rotation == 270 {
                //             println!("Page {page_num}: Rotate {rotation}");
                //             width_index = 3;
                //         }
                //     }
                //     if let Ok(Object::Array(arr)) = dict.get_mut(b"MediaBox") {
                //         if let Some(Object::Real(width)) = arr.get_mut(width_index) {
                //             text_start_width = *width;
                //             *width *= 1.5;
                //         } else if let Some(Object::Integer(width)) = arr.get_mut(width_index) {
                //             text_start_width = *width as f32;
                //             *width = (*width as f64 * 1.5) as i64;
                //         }
                //     }
                //     if let Ok(Object::Array(arr)) = dict.get_mut(b"CropBox") {
                //         if let Some(Object::Real(width)) = arr.get_mut(width_index) {
                //             *width *= 1.5;
                //         } else if let Some(Object::Integer(width)) = arr.get_mut(width_index) {
                //             *width = (*width as f64 * 1.5) as i64;
                //         }
                //     }
                // }
                // 嵌入字体
                // let resources = self.doc.get_or_create_resources(page_id)?;
                // if let Object::Dictionary(res_dict) = resources {
                //     let fonts = res_dict.get_mut(b"Font")?;
                //     // extend 防止覆盖原来字体
                //     fonts.as_dict_mut()?.extend(&dictionary! {
                //         self.font_name.clone() => font_id,
                //     });
                // }
                let mut bytes = vec![];
                bytes.push(254u8);
                bytes.push(255u8);
                bytes.append(
                    &mut translated_text
                        .encode_utf16()
                        .map(|it| u16::to_be_bytes(it))
                        .flatten()
                        .collect::<Vec<u8>>(),
                );
                // let content = Content {
                //     operations: vec![
                //         Operation::new("BT", vec![]),
                //         Operation::new("Tf", vec![self.font_name.clone().into(), 12.into()]), // 设置字体和大小
                //         Operation::new("Td", vec![(text_start_width + 10.0).into(), (200).into()]), // 设置文本位置
                //         Operation::new(
                //             "Tj",
                //             vec![Object::String(bytes, StringFormat::Hexadecimal)],
                //         ),
                //         Operation::new("ET", vec![]),
                //     ],
                // };

                // let stream = Stream::new(dictionary! {}, content.encode()?);
                // let _stream_id = self.doc.add_object(stream);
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
                if let Ok(page) = self.doc.get_object_mut(page_id) {
                    if let Object::Dictionary(dict) = page {
                        let mut annots = vec![];
                        annots.push(highlight_id.into());
                        dict.set("Annots", Object::Array(annots)); // 添加新注释
                    }
                }
                // self.doc.add_to_page_content(page_id, content)?;
            }
        }
        let _ = self.doc.save("test.pdf");
        Ok(())
    }

    // pub fn embed_font(&mut self) -> Result<(u32, u16)> {
    //     let data = std::fs::read(&self.font_path)?;
    //     let mut font_data = lopdf::FontData::new(&data, self.font_name.clone());
    //     // font_data.set_encoding("Identity-H".to_owned());

    //     let font_id = self.doc.add_font(font_data)?;
    //     Ok(font_id)
    // }

    // pub fn embed_font(&mut self) -> Result<(u32, u16)> {
    //     // 读取字体文件
    //     let mut font_file = File::open(&self.font_path)?;
    //     let mut font_data = Vec::new();
    //     font_file.read_to_end(&mut font_data)?;

    //     // 创建字体流
    //     let font_stream = Stream::new(
    //         dictionary! {
    //             "Type" => "Font",
    //             "Subtype" => "TrueType",
    //             "Length1" => font_data.len() as i64,
    //         },
    //         font_data,
    //     );

    //     // 添加字体流到文档
    //     let font_stream_id = self.doc.add_object(font_stream);

    //     // 创建字体描述符
    //     let font_descriptor = dictionary! {
    //         "Type" => "FontDescriptor",
    //         "FontName" => self.font_name.clone(),
    //         "FontFile2" => font_stream_id,
    //         "Flags" => 4,  // Symbolic
    //         "FontBBox" => vec![Object::Integer(-1000), Object::Integer(-500), Object::Integer(2000), Object::Integer(1000)],
    //         "ItalicAngle" => Object::Integer(0),
    //         "Ascent" => Object::Integer(1000),
    //         "Descent" => Object::Integer(-200),
    //         "CapHeight" => Object::Integer(750),
    //         "StemV" => Object::Integer(80),
    //     };
    //     let font_descriptor_id = self.doc.add_object(font_descriptor);

    //     // 创建 CIDFont 字体字典
    //     let cid_font_dict = dictionary! {
    //         "Type" => "Font",
    //         "Subtype" => "CIDFontType2",
    //         "BaseFont" => self.font_name.clone(),
    //         "CIDSystemInfo" => dictionary! {
    //             "Registry" => "Adobe",
    //             "Ordering" => "GB1",
    //             "Supplement" => 0,
    //         },
    //         "FontDescriptor" => font_descriptor_id,
    //         "DW" => 1000,
    //     };
    //     let cid_font_id = self.doc.add_object(cid_font_dict);

    //     // 创建 Type0 字体字典
    //     let font_dict = dictionary! {
    //         "Type" => "Font",
    //         "Subtype" => "Type0",
    //         "BaseFont" => self.font_name.clone(),
    //         "Encoding" => "Identity-H",
    //         "DescendantFonts" => vec![cid_font_id.into()],
    //     };
    //     let font_id = self.doc.add_object(font_dict);

    //     // 返回字体 ID
    //     Ok(font_id)
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pdf() {
        // let font_path = "/Users/cakeal/Library/Fonts/MapleMonoNormal-NF-CN-Medium.ttf";
        let mut pdf = Pdf::new("/Users/cakeal/Downloads/TestPDF.pdf").unwrap();
        dbg!(pdf.parse_pdf().unwrap());
    }
}
