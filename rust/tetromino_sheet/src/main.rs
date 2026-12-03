use image::{ImageBuffer, Rgba};

const CELL: u32 = 32;
const GAP: u32 = 8;

struct Piece {
    name: &'static str,
    color: [u8; 4],
    blocks: &'static [(u32, u32)],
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

    let tile_size = 4 * CELL;
    let width = pieces.len() as u32 * tile_size + (pieces.len() as u32 - 1) * GAP;
    let height = tile_size;

    // Transparent background.
    let mut sheet: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(width, height, Rgba([0, 0, 0, 0]));

    for (index, piece) in pieces.iter().enumerate() {
        let tile_x = index as u32 * (tile_size + GAP);

        for &(block_x, block_y) in piece.blocks {
            let x0 = tile_x + block_x * CELL;
            let y0 = block_y * CELL;

            // Fill each block, leaving a 1-pixel inset for a simple outline.
            for y in (y0 + 1)..(y0 + CELL - 1) {
                for x in (x0 + 1)..(x0 + CELL - 1) {
                    sheet.put_pixel(x, y, Rgba(piece.color));
                }
            }
        }

        println!("Rendered {}", piece.name);
    }

    sheet.save("tetrominoes.png")?;
    println!("Saved tetrominoes.png ({width}×{height})");

    Ok(())
}
