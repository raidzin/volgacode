use std::io::Cursor;

use image::ImageFormat;
use volgacode::{CodeConfig, CodeType};

const CODE: &str = "30018312121215";

fn main() {
    let image = volgacode::create_barcode(CODE, CodeType::Itf, CodeConfig::default()).unwrap();
    // image = add_label(image, label, font_height);

    image.save("demo.png").unwrap();

    let mut raw_image = Cursor::new(Vec::new());

    image.write_to(&mut raw_image, ImageFormat::Png).unwrap();

    std::fs::write("demo2.png", raw_image.into_inner()).unwrap();
}

// fn create_barcode(code: &str, height: u32, xdim: u32) -> RgbaImage {
//     let barcode = TF::interleaved(code).unwrap();
//     let encoded = barcode.encode();

//     let image = Image::PNG {
//         height,
//         xdim,
//         rotation: Rotation::Zero,
//         foreground: Color::black(),
//         background: Color::white(),
//     };

//     let image = image.generate_buffer(encoded).unwrap();

//     image
// }

// fn add_border(barcode: &RgbaImage, border: u32) -> RgbaImage {
//     let (width, height) = barcode.dimensions();
//     let (bordered_width, bordered_height) = (width + 2 * border, height + 2 * border);

//     let mut image = RgbaImage::new(bordered_width, bordered_height);

//     for i in 0..border {
//         let rect =
//             Rect::at(i as i32, i as i32).of_size(bordered_width - 2 * i, bordered_height - 2 * i);
//         image = draw_hollow_rect(&mut image, rect, Rgba::from([0, 0, 0, 255]));
//     }

//     imageops::overlay(&mut image, barcode, border as i64, border as i64);

//     image
// }

// fn add_label(barcode: &RgbaImage, label: &str, font_height: u32) -> RgbaImage {
//     let (width, height) = barcode.dimensions();
//     let (labeled_width, labeled_height) = (width, height + 2 * font_height);

//     let mut image = RgbaImage::new(labeled_width, labeled_height);

//     image = draw_filled_rect(
//         &image,
//         Rect::at(0, 0).of_size(labeled_width, labeled_height),
//         Rgba::from([255; 4]),
//     );

//     image
// }
