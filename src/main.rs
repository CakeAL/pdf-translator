use lopdf::{
    content::{Content, Operation}, dictionary, Document, Object, Stream, StringFormat
};

mod pdf;
mod translate;

// fn main() {
//     let font_path = "/Users/cakeal/Library/Fonts/MapleMonoNormal-NF-CN-Medium.ttf";
// }

fn main() {
    let mut doc = Document::with_version("1.7");
    // doc.reference_table = Xref::new(0, super::XrefType::CrossReferenceTable);
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Courier",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });
    let str = "مرحبا بالعالم!";
    let mut bytes = vec![];
    bytes.push(254u8);
    bytes.push(255u8);
    bytes.append(
        &mut str
            .encode_utf16()
            .map(|it| u16::to_be_bytes(it))
            .flatten()
            .collect::<Vec<u8>>(),
    );

    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 48.into()]),
            Operation::new("Td", vec![100.into(), 600.into()]),
            Operation::new("Tj", vec![Object::string_literal("hello")]),
            Operation::new("ET", vec![]),
        ],
    };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
        // hardcoded id, please don't copy this yourself :D
        "Annots" => vec![(6u32, 0u16).into()],
    });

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
    let _highlight_id = doc.add_object(highlight);

    let pages = dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
        "Resources" => resources_id,
        "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
    };

    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save("example.pdf").unwrap();
}
