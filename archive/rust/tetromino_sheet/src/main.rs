use image::{ImageBuffer, Rgba};
use std::collections::BTreeSet;
use std::f64::consts::PI;

const CELL: u32 = 32;
const FRAMES_PER_ROW: usize = 4;

struct Piece {
    name: &'static str,
    color: [u8; 4],
    blocks: &'static [(i32, i32)],
}

fn draw_rotated_frame(
    sheet: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    frame_x: u32,
    blocks: &[(i32, i32)],
    color: [u8; 4],
    angle: f64,
) {
    let tile = (6 * CELL) as f64;
    let center = tile / 2.0;
    let (sin, cos) = angle.sin_cos();

    // In the pixel loops, use:
    for py in 0..(6 * CELL) {
        for px in 0..(6 * CELL) {
            let dx = px as f64 + 0.5 - center;
            let dy = py as f64 + 0.5 - center;

            let source_x = cos * dx + sin * dy + center - CELL as f64;
            let source_y = -sin * dx + cos * dy + center - CELL as f64;

            let cell_x = (source_x / CELL as f64).floor() as i32;
            let cell_y = (source_y / CELL as f64).floor() as i32;

            if blocks.contains(&(cell_x, cell_y)) {
                let in_cell_x = source_x % CELL as f64;
                let in_cell_y = source_y % CELL as f64;

                if in_cell_x >= 1.0
                    && in_cell_x < CELL as f64 - 1.0
                    && in_cell_y >= 1.0
                    && in_cell_y < CELL as f64 - 1.0
                {
                    sheet.put_pixel(frame_x + px, py, Rgba(color));
                }
            }
        }
    }
}

fn normalize(blocks: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let min_x = blocks.iter().map(|(x, _)| *x).min().unwrap();
    let min_y = blocks.iter().map(|(_, y)| *y).min().unwrap();

    let mut result: Vec<_> = blocks.iter().map(|(x, y)| (x - min_x, y - min_y)).collect();

    result.sort_unstable();
    result
}

fn rotations(blocks: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    let mut current = blocks.to_vec();

    for _ in 0..4 {
        let normalized = normalize(&current);

        if seen.insert(normalized.clone()) {
            result.push(normalized);
        }

        // Rotate 90 degrees, then normalize on the next iteration.
        current = current.iter().map(|(x, y)| (-*y, *x)).collect();
    }

    result
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pieces = [
        Piece {
            name: "I",
            color: [0, 220, 230, 255],
            blocks: &[(0, 1), (1, 1), (2, 1), (3, 1)],
        },
        Piece {
            name: "O",
            color: [245, 220, 40, 255],
            blocks: &[(1, 0), (2, 0), (1, 1), (2, 1)],
        },
        Piece {
            name: "T",
            color: [170, 70, 220, 255],
            blocks: &[(1, 0), (0, 1), (1, 1), (2, 1)],
        },
        Piece {
            name: "S",
            color: [70, 200, 90, 255],
            blocks: &[(1, 0), (2, 0), (0, 1), (1, 1)],
        },
        Piece {
            name: "Z",
            color: [230, 60, 65, 255],
            blocks: &[(0, 0), (1, 0), (1, 1), (2, 1)],
        },
        Piece {
            name: "J",
            color: [60, 100, 230, 255],
            blocks: &[(0, 0), (0, 1), (1, 1), (2, 1)],
        },
        Piece {
            name: "L",
            color: [240, 145, 45, 255],
            blocks: &[(2, 0), (0, 1), (1, 1), (2, 1)],
        },
    ];

    let tile_size = 6 * CELL;

    for piece in &pieces {
        let frames = rotations(piece.blocks);
        let rows = frames.len().div_ceil(FRAMES_PER_ROW);
        let cols = frames.len().min(FRAMES_PER_ROW);

        let _width = cols as u32 * tile_size;
        let _height = rows as u32 * tile_size;

        let tile_size = 6 * CELL;
        let frame_count = 8;

        let mut sheet: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(tile_size * frame_count, tile_size, Rgba([0, 0, 0, 0]));

        for frame in 0..frame_count {
            let angle = frame as f64 * PI / 4.0;
            let frame_x = frame * tile_size;

            draw_rotated_frame(&mut sheet, frame_x, piece.blocks, piece.color, angle);
        }

        let filename = format!("{}.png", piece.name);
        sheet.save(&filename)?;
        println!("Saved {filename} (8 rotation frames)");

        let filename = format!("{}.png", piece.name);
        sheet.save(&filename)?;
        println!("Saved {filename} ({} orientations)", frames.len());
    }

    Ok(())
}
