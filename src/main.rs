use itertools::Itertools;

use macroquad::prelude::*;

const SQUARE_SIZE: f32 = 100.0;
const SQUARE_COLOR_LIGHT: Color = Color::from_rgba(0xF0, 0xD9, 0xB5, 0xFF);
const SQUARE_COLOR_DARK: Color = Color::from_rgba(0xB5, 0x88, 0x63, 0xFF);

fn draw_board_background() {
    for (x, y) in (0..8).cartesian_product(0..8) {
        let color = if (x + y) % 2 == 0 {
            SQUARE_COLOR_LIGHT
        } else {
            SQUARE_COLOR_DARK
        };

        draw_rectangle(
            x as f32 * SQUARE_SIZE,
            y as f32 * SQUARE_SIZE,
            SQUARE_SIZE,
            SQUARE_SIZE,
            color,
        );
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "MiniUCI".to_owned(),
        window_width: SQUARE_SIZE as i32 * 8,
        window_height: SQUARE_SIZE as i32 * 8,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_board_background();
        next_frame().await;
    }
}
