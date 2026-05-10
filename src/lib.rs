#![warn(clippy::all, rust_2018_idioms)]

mod app;
pub use app::App;

mod find_components;
pub use find_components::find_components;

mod matrix_input_page;
pub use matrix_input_page::render_matrix_input;
