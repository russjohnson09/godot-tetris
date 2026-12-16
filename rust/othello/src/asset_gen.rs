// Asset generation utility: panicking on failure to write assets is correct
// behavior (similar to build scripts). This is a documented exception per
// docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD - asset_gen.rs is
// excluded from coverage floors as generation code.
#![allow(clippy::unwrap_used)]

use image::{Rgba, RgbaImage};
use std::fs;

#[allow(dead_code)]
pub fn generate_assets() {
    fs::create_dir_all("assets").unwrap();

    // 1. Board background texture (e.g. 64x64 wood/green texture)
    let mut board_img = RgbaImage::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let base = 120;
            let variation = ((x ^ y) & 7) as u8 * 4;
            let val = base + variation;
            board_img.put_pixel(x, y, Rgba([34, val, 34, 255]));
        }
    }
    board_img.save("assets/board.png").unwrap();

    // 2. Black piece sprite (64x64 circle with nice bevel and distinct edge)
    let mut black_img = RgbaImage::new(64, 64);
    let center = 32.0;
    let radius = 28.0;
    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius {
                let edge_zone = dist > radius - 4.0;
                let factor = if edge_zone {
                    0.85
                } else {
                    1.0 - (dist / radius) * 0.25
                };
                let c = (60.0 * factor) as u8;
                let alpha = if dist > radius - 1.5 {
                    ((radius - dist) * 255.0).clamp(0.0, 255.0) as u8
                } else {
                    255
                };
                black_img.put_pixel(x, y, Rgba([c, c, c, alpha]));
            } else if dist <= radius + 1.5 {
                let alpha = ((radius + 1.5 - dist) * 180.0).clamp(0.0, 180.0) as u8;
                black_img.put_pixel(x, y, Rgba([10, 10, 10, alpha]));
            } else {
                black_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
    black_img.save("assets/black_piece.png").unwrap();

    // 3. White piece sprite (64x64 circle with bevel and distinct edge)
    let mut white_img = RgbaImage::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius {
                let edge_zone = dist > radius - 4.0;
                let factor = if edge_zone {
                    0.75
                } else {
                    1.0 - (dist / radius) * 0.15
                };
                let r = (245.0 * factor) as u8;
                let g = (245.0 * factor) as u8;
                let b = (235.0 * factor) as u8;
                let alpha = if dist > radius - 1.5 {
                    ((radius - dist) * 255.0).clamp(0.0, 255.0) as u8
                } else {
                    255
                };
                white_img.put_pixel(x, y, Rgba([r, g, b, alpha]));
            } else if dist <= radius + 1.5 {
                let alpha = ((radius + 1.5 - dist) * 150.0).clamp(0.0, 150.0) as u8;
                white_img.put_pixel(x, y, Rgba([120, 120, 120, alpha]));
            } else {
                white_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
    white_img.save("assets/white_piece.png").unwrap();
}

#[allow(dead_code)]
pub fn generate_sounds() {
    fs::create_dir_all("assets").unwrap();

    let sample_rate: u32 = 22050;
    let duration_secs = 0.1;
    let num_samples = (sample_rate as f32 * duration_secs) as usize;
    let data_size = (num_samples * 2) as u32;
    let file_size = 36 + data_size;

    let mut buffer = Vec::new();
    buffer.extend_from_slice(b"RIFF");
    buffer.extend_from_slice(&file_size.to_le_bytes());
    buffer.extend_from_slice(b"WAVE");

    buffer.extend_from_slice(b"fmt ");
    buffer.extend_from_slice(&16u32.to_le_bytes());
    buffer.extend_from_slice(&1u16.to_le_bytes());
    buffer.extend_from_slice(&1u16.to_le_bytes());
    buffer.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate * 2;
    buffer.extend_from_slice(&byte_rate.to_le_bytes());
    buffer.extend_from_slice(&2u16.to_le_bytes());
    buffer.extend_from_slice(&16u16.to_le_bytes());

    buffer.extend_from_slice(b"data");
    buffer.extend_from_slice(&data_size.to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let sample =
            (32767.0 * (t * 400.0 * std::f32::consts::PI).sin() * (1.0 - t / duration_secs)) as i16;
        buffer.extend_from_slice(&sample.to_le_bytes());
    }

    fs::write("assets/place.wav", &buffer).unwrap();
    fs::write("assets/flip.wav", &buffer).unwrap();

    fs::write("assets/jingle.wav", generate_jingle()).unwrap();
}

/// Synthesizes a short ascending arpeggio (C5, E5, G5) as a WAV file.
fn generate_jingle() -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let note_freqs: [f32; 3] = [523.25, 659.25, 783.99];
    let note_duration_secs = 0.15;
    let total_duration_secs = note_duration_secs * note_freqs.len() as f32;
    let num_samples = (sample_rate as f32 * total_duration_secs) as usize;
    let data_size = (num_samples * 2) as u32;
    let file_size = 36 + data_size;

    let mut buffer = Vec::new();
    buffer.extend_from_slice(b"RIFF");
    buffer.extend_from_slice(&file_size.to_le_bytes());
    buffer.extend_from_slice(b"WAVE");

    buffer.extend_from_slice(b"fmt ");
    buffer.extend_from_slice(&16u32.to_le_bytes());
    buffer.extend_from_slice(&1u16.to_le_bytes());
    buffer.extend_from_slice(&1u16.to_le_bytes());
    buffer.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate * 2;
    buffer.extend_from_slice(&byte_rate.to_le_bytes());
    buffer.extend_from_slice(&2u16.to_le_bytes());
    buffer.extend_from_slice(&16u16.to_le_bytes());

    buffer.extend_from_slice(b"data");
    buffer.extend_from_slice(&data_size.to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let note_index = ((t / note_duration_secs) as usize).min(note_freqs.len() - 1);
        let note_t = t - note_index as f32 * note_duration_secs;
        let freq = note_freqs[note_index];
        let sample = (32767.0
            * (2.0 * std::f32::consts::PI * freq * note_t).sin()
            * (1.0 - note_t / note_duration_secs)) as i16;
        buffer.extend_from_slice(&sample.to_le_bytes());
    }

    buffer
}
