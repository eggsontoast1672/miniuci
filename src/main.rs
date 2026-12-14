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
    let mut assets = board::AssetCache::init();
    let board = chess::Board::default();

    loop {
        clear_background(BLACK);
        board::draw_background();
        board::draw_pieces(board, &mut assets);
        next_frame().await;
    }
}
