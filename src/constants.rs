use raylib::prelude::Color;

pub struct WINDOW;
impl WINDOW {
    pub const TITLE: &str = "minesweeper-rust";

    pub const HEIGHT: i32 = 600;
    pub const WIDTH: i32 = 800;
}

pub struct GRID;
impl GRID {
    // Symbols
    pub const CELL_MINE_SYMBOL: &str = "*";
    pub const CELL_FLAG_SYMBOL: &str = " |>";

    // Colors
    pub const CELL_REVEALED_MINE_COLOR: Color = Color::RED;

    pub const CELL_REVEALED_COLOR: Color = Color::LIGHTGRAY;
    pub const CELL_HIDDEN_COLOR: Color = Color::GRAY;

    pub const CELL_OUTLINE_COLOR: Color = Color::BLACK;

    pub const CELL_NUMBER_COLORS: [Color; 8] = [
        Color::BLUE,
        Color::GREEN,
        Color::RED,
        Color::DARKBLUE,
        Color::MAROON,
        Color::DARKGREEN,
        Color::BLACK,
        Color::GRAY,
    ];

    // Misc
    pub const CELL_SIZE: i32 = 32;
}