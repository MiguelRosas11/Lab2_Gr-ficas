use raylib::prelude::*;

const GRID_WIDTH: usize = 160;
const GRID_HEIGHT: usize = 100;
const SCALE: i32 = 8;
const STEP_SECONDS: f32 = 0.075;

#[derive(Clone)]
struct Life {
    cells: Vec<bool>,
    next: Vec<bool>,
    generation: u64,
}

impl Life {
    fn new() -> Self {
        let mut life = Self {
            cells: vec![false; GRID_WIDTH * GRID_HEIGHT],
            next: vec![false; GRID_WIDTH * GRID_HEIGHT],
            generation: 0,
        };
        life.seed_showcase();
        life
    }

    fn index(x: usize, y: usize) -> usize {
        y * GRID_WIDTH + x
    }

    fn alive(&self, x: usize, y: usize) -> bool {
        self.cells[Self::index(x % GRID_WIDTH, y % GRID_HEIGHT)]
    }

    fn set(&mut self, x: usize, y: usize) {
        if x < GRID_WIDTH && y < GRID_HEIGHT {
            let index = Self::index(x, y);
            self.cells[index] = true;
        }
    }

    fn place(&mut self, origin_x: usize, origin_y: usize, pattern: &[&str]) {
        for (dy, row) in pattern.iter().enumerate() {
            for (dx, cell) in row.bytes().enumerate() {
                if cell == b'#' {
                    self.set(origin_x + dx, origin_y + dy);
                }
            }
        }
    }

    fn seed_showcase(&mut self) {
        // Still lifes.
        self.place(8, 8, &["##", "##"]); // block
        self.place(25, 8, &[".##.", "#..#", ".##."]); // beehive
        self.place(43, 8, &[".##.", "#..#", ".#.#", "..#.", "..#.", ".##."]); // loaf
        self.place(62, 9, &[".#.", "#.#", ".#."]); // boat/tub-inspired

        // Oscillators.
        self.place(10, 30, &["###"]); // blinker
        self.place(28, 29, &[".###", "###."]); // toad
        self.place(48, 28, &["##..", "##..", "..##", "..##"]); // beacon
        self.place(
            72,
            24,
            &[
                "..###...###..",
                ".............",
                ".#...#.#...#.",
                ".#...#.#...#.",
                ".#...#.#...#.",
                "..###...###..",
            ],
        ); // compact pulsar-inspired oscillator

        // Spaceships and a moving stream.
        self.place(12, 62, &[".#.", "..#", "###"]); // glider
        self.place(38, 58, &[".#..#", "#....", "#...#", "####."]); // LWSS
        self.place(78, 55, &["..#...#..", "#.#.#.#.#", ".#...#..."]); // puffer-like seed
        self.place(
            112,
            64,
            &[
                "###...###",
                ".........",
                "..#...#..",
                "..#...#..",
                "###...###",
            ],
        );

        // A long-lived, dense central garden so the initial scene fills the screen.
        for y in (38..92).step_by(6) {
            for x in (96..150).step_by(7) {
                self.place(x, y, &[".#.", "###", ".#."]);
            }
        }
    }

    fn step(&mut self) {
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let mut neighbors = 0;
                for offset_y in [-1isize, 0, 1] {
                    for offset_x in [-1isize, 0, 1] {
                        if offset_x == 0 && offset_y == 0 {
                            continue;
                        }
                        let nx = (x as isize + offset_x).rem_euclid(GRID_WIDTH as isize) as usize;
                        let ny = (y as isize + offset_y).rem_euclid(GRID_HEIGHT as isize) as usize;
                        neighbors += self.alive(nx, ny) as u8;
                    }
                }
                let alive = self.alive(x, y);
                self.next[Self::index(x, y)] =
                    matches!((alive, neighbors), (true, 2 | 3) | (false, 3));
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
        self.generation += 1;
    }

    fn reset(&mut self) {
        self.cells.fill(false);
        self.next.fill(false);
        self.generation = 0;
        self.seed_showcase();
    }
}

fn render(framebuffer: &mut Image, life: &Life) {
    // Intentionally no framebuffer clear here: each cell overwrites its prior state.
    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let color = if life.alive(x, y) {
                Color::new(164, 255, 176, 255)
            } else {
                Color::new(8, 14, 27, 255)
            };
            framebuffer.draw_pixel(x as i32, y as i32, color);
        }
    }
}

fn main() {
    let window_width = GRID_WIDTH as i32 * SCALE;
    let window_height = GRID_HEIGHT as i32 * SCALE;
    let (mut rl, thread) = raylib::init()
        .size(window_width, window_height)
        .title("Conway's Game of Life - Lab 2")
        .build();
    rl.set_target_fps(60);

    let mut framebuffer = Image::gen_image_color(
        GRID_WIDTH as i32,
        GRID_HEIGHT as i32,
        Color::new(8, 14, 27, 255),
    );
    let mut texture = rl
        .load_texture_from_image(&thread, &framebuffer)
        .expect("could not create framebuffer texture");
    let mut life = Life::new();
    let mut paused = false;
    let mut accumulator = 0.0;

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            paused = !paused;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_R) {
            life.reset();
        }
        if rl.is_key_pressed(KeyboardKey::KEY_N) && paused {
            life.step();
        }

        accumulator += rl.get_frame_time();
        if !paused && accumulator >= STEP_SECONDS {
            life.step();
            accumulator = 0.0;
        }

        render(&mut framebuffer, &life);
        let pixels: Vec<u8> = framebuffer
            .get_image_data()
            .iter()
            .flat_map(|color| [color.r, color.g, color.b, color.a])
            .collect();
        texture
            .update_texture(&pixels)
            .expect("could not upload framebuffer");

        let mut draw = rl.begin_drawing(&thread);
        draw.clear_background(Color::BLACK);
        draw.draw_texture_ex(&texture, Vector2::zero(), 0.0, SCALE as f32, Color::WHITE);
        draw.draw_rectangle(10, 10, 400, 46, Color::new(0, 0, 0, 170));
        draw.draw_text(
            &format!("Generation: {}", life.generation),
            18,
            16,
            20,
            Color::RAYWHITE,
        );
        draw.draw_text(
            "[Space] pause  [N] step  [R] reset",
            18,
            36,
            14,
            Color::LIGHTGRAY,
        );
    }
}
