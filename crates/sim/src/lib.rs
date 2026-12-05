pub mod ai;
pub mod data;
pub mod game;
pub mod map;
pub mod snap;

pub use data::*;
pub use game::*;
pub use map::*;
pub use snap::*;

pub fn ai_step(game: &mut game::Game) {
    ai::think_all(game);
}
