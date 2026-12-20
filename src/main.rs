mod app;
mod assets;
mod board;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "MiniUCI".to_owned(),
        window_width: board::SQUARE_SIZE as i32 * 8,
        window_height: board::SQUARE_SIZE as i32 * 8,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = app::State::init();

    loop {
        app.update();

        clear_background(BLACK);
        app.render();
        next_frame().await;
    }
}
