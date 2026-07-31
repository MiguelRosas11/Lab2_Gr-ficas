use gif::{Encoder, Frame, Repeat};
use std::fs::File;

const W: usize = 160;
const H: usize = 100;
const CELL: usize = 5;

fn index(x: usize, y: usize) -> usize {
    y * W + x
}

fn place(cells: &mut [bool], ox: usize, oy: usize, rows: &[&str]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, value) in row.bytes().enumerate() {
            if value == b'#' && ox + x < W && oy + y < H {
                cells[index(ox + x, oy + y)] = true;
            }
        }
    }
}

fn step(cells: &mut Vec<bool>) {
    let mut next = vec![false; W * H];
    for y in 0..H {
        for x in 0..W {
            let mut n = 0;
            for dy in [-1isize, 0, 1] {
                for dx in [-1isize, 0, 1] {
                    if dx != 0 || dy != 0 {
                        let nx = (x as isize + dx).rem_euclid(W as isize) as usize;
                        let ny = (y as isize + dy).rem_euclid(H as isize) as usize;
                        n += cells[index(nx, ny)] as u8;
                    }
                }
            }
            next[index(x, y)] = matches!((cells[index(x, y)], n), (true, 2 | 3) | (false, 3));
        }
    }
    *cells = next;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cells = vec![false; W * H];
    place(&mut cells, 12, 15, &[".#.", "..#", "###"]);
    place(&mut cells, 46, 14, &[".#..#", "#....", "#...#", "####."]);
    place(&mut cells, 90, 20, &["##..", "##..", "..##", "..##"]);
    place(&mut cells, 25, 52, &[".###", "###."]);
    place(
        &mut cells,
        68,
        45,
        &[
            "..###...###..",
            ".#...#.#...#.",
            ".#...#.#...#.",
            "..###...###..",
        ],
    );
    for y in (58..94).step_by(6) {
        for x in (100..150).step_by(7) {
            place(&mut cells, x, y, &[".#.", "###", ".#."]);
        }
    }

    let mut output = File::create("demo.gif")?;
    let mut encoder = Encoder::new(&mut output, (W * CELL) as u16, (H * CELL) as u16, &[])?;
    encoder.set_repeat(Repeat::Infinite)?;
    for _ in 0..100 {
        let mut pixels = vec![0u8; W * H * CELL * CELL * 3];
        for y in 0..H {
            for x in 0..W {
                let color = if cells[index(x, y)] {
                    [164, 255, 176]
                } else {
                    [8, 14, 27]
                };
                for py in 0..CELL {
                    for px in 0..CELL {
                        let dst = (((y * CELL + py) * W * CELL) + x * CELL + px) * 3;
                        pixels[dst..dst + 3].copy_from_slice(&color);
                    }
                }
            }
        }
        let mut frame = Frame::from_rgb((W * CELL) as u16, (H * CELL) as u16, &pixels);
        frame.delay = 6;
        encoder.write_frame(&frame)?;
        step(&mut cells);
    }
    Ok(())
}
