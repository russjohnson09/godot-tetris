use image::{Rgba, RgbaImage};
use std::fs;
use std::path::Path;

fn main() {
    fs::create_dir_all("assets").unwrap();

    // 1. Board background texture (e.g. 64x64 wood/green texture)
    let mut board_img = RgbaImage::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            // subtle gradient/noise
            let base = 120;
            let variation = ((x ^ y) & 7) as u8 * 4;
            let val = base + variation;
            board_img.put_pixel(x, y, Rgba([34, val, 34, 255]));
        }
    }
    board_img.save("assets/board.png").unwrap();

    // 2. Black piece sprite (64x64 circle with nice bevel)
    let mut black_img = RgbaImage::new(64, 64);
    let center = 32.0;
    let radius = 28.0;
    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius {
                let factor = 1.0 - (dist / radius) * 0.3;
                let c = (40.0 * factor) as u8;
                let alpha = if dist > radius - 1.5 {
                    // anti-aliasing edge
                    ((radius - dist) * 255.0).clamp(0.0, 255.0) as u8
                } else {
                    255
                };
                black_img.put_pixel(x, y, Rgba([c, c, c, alpha]));
            } else {
                black_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
    black_img.save("assets/black_piece.png").unwrap();

    // 3. White piece sprite (64x64 circle with bevel)
    let mut white_img = RgbaImage::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius {
                let factor = 1.0 - (dist / radius) * 0.2;
                let r = (240.0 * factor) as u8;
                let g = (240.0 * factor) as u8;
                let b = (230.0 * factor) as u8;
                let alpha = if dist > radius - 1.5 {
                    ((radius - dist) * 255.0).clamp(0.0, 255.0) as u8
                } else {
                    255
                };
                white_img.put_pixel(x, y, Rgba([r, g, b, alpha]));
            } else {
                white_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
    white_img.save("assets/white_piece.png").unwrap();

    println!("Assets generated successfully!");
}
