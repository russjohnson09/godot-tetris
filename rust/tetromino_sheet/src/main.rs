use image::{ImageBuffer, Rgba};
use std::collections::BTreeSet;

const CELL: u32 = 32;
const FRAMES_PER_ROW: usize = 4;

struct Piece {
    name: &'static str,
    color: [u8; 4],
    blocks: &'static [(i32, i32)],
}

fn normalize(blocks: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let min_x = blocks.iter().map(|(x, _)| *x).min().unwrap();
    let min_y = blocks.iter().map(|(_, y)| *y).min().unwrap();

    let mut result: Vec<_> = blocks
        .iter()
        .map(|(x, y)| (x - min_x, y - min_y))
        .collect();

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
        Piece { name: "I", color: [0, 220, 230, 255], blocks: &[(0, 1), (1, 1), (2, 1), (3, 1)] },
        Piece { name: "O", color: [245, 220, 40, 255], blocks: &[(1, 0), (2, 0), (1, 1), (2, 1)] },
        Piece { name: "T", color: [170, 70, 220, 255], blocks: &[(1, 0), (0, 1), (1, 1), (2, 1)] },
        Piece { name: "S", color: [70, 200, 90, 255], blocks: &[(1, 0), (2, 0), (0, 1), (1, 1)] },
        Piece { name: "Z", color: [230, 60, 65, 255], blocks: &[(0, 0), (1, 0), (1, 1), (2, 1)] },
        Piece { name: "J", color: [60, 100, 230, 255], blocks: &[(0, 0), (0, 1), (1, 1), (2, 1)] },
        Piece { name: "L", color: [240, 145, 45, 255], blocks: &[(2, 0), (0, 1), (1, 1), (2, 1)] },
    ];

    let tile_size = 4 * CELL;

    for piece in &pieces {
        let frames = rotations(piece.blocks);
        let rows = frames.len().div_ceil(FRAMES_PER_ROW);
        let cols = frames.len().min(FRAMES_PER_ROW);

        let width = cols as u32 * tile_size;
        let height = rows as u32 * tile_size;

        let mut sheet: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(width, height, Rgba([0, 0, 0, 0]));

        for (frame_index, blocks) in frames.iter().enumerate() {
            let frame_x = (frame_index % FRAMES_PER_ROW) as u32 * tile_size;
            let frame_y = (frame_index / FRAMES_PER_ROW) as u32 * tile_size;

            let shape_width = blocks.iter().map(|(x, _)| *x as u32).max().unwrap() + 1;
            let shape_height = blocks.iter().map(|(_, y)| *y as u32).max().unwrap() + 1;

            // Center each orientation in its 4×4-cell frame.
            let offset_x = (4 - shape_width) / 2;
            let offset_y = (4 - shape_height) / 2;

            for &(x, y) in blocks {
                let x0 = frame_x + (offset_x + x as u32) * CELL;
                let y0 = frame_y + (offset_y + y as u32) * CELL;

                for py in (y0 + 1)..(y0 + CELL - 1) {
                    for px in (x0 + 1)..(x0 + CELL - 1) {
                        sheet.put_pixel(px, py, Rgba(piece.color));
                    }
                }
            }
        }

        let filename = format!("{}.png", piece.name);
        sheet.save(&filename)?;
        println!("Saved {filename} ({} orientations)", frames.len());
    }

    Ok(())
}