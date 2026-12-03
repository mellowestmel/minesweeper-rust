use raylib::prelude::*;

mod constants;
mod render;
mod game;

fn main() {
    let (mut raylib_handle, raylib_thread) = render::init();

    // grid config, replace with like a difficulty system or smth later
    let grid_size_x = 15;
    let grid_size_y = 15;
    let mine_count = (grid_size_x * grid_size_y) / 5;

    let mut current_grid = game::grid::Grid::create(grid_size_x, grid_size_y, mine_count);

    while !raylib_handle.window_should_close() {
        if raylib_handle.is_key_released(KeyboardKey::KEY_R) {
            current_grid = game::grid::Grid::create(grid_size_x, grid_size_y, mine_count);
        }

        current_grid.step(&raylib_handle);

        let mut drawing = raylib_handle.begin_drawing(&raylib_thread);
        drawing.clear_background(Color::GRAY);

        render::draw_grid(&mut drawing, &current_grid);
        render::draw_remaining_mine_count(&mut drawing, &current_grid);
    }
}