use k1_sim::data::Race;
use k1_sim::game::Game;
use k1_sim::snap::{catalog_json, snapshot};
use wasm_bindgen::prelude::*;

static mut GAME: Option<Game> = None;

fn game() -> &'static mut Game {
    unsafe { GAME.as_mut().expect("game") }
}

#[wasm_bindgen]
pub fn start_game(map_id: &str, seed: u32, slots_json: &str) -> Result<(), String> {
    let slots: Vec<Slot> = serde_json::from_str(slots_json).map_err(|e| e.to_string())?;
    let packed: Vec<(Race, u8, bool, u8, String)> = slots.into_iter().map(|s| {
        let race = match s.race {
            1 => Race::Protoss,
            2 => Race::Zerg,
            _ => Race::Terran,
        };
        (race, s.team, s.computer, s.difficulty, s.name)
    }).collect();
    unsafe { GAME = Some(Game::new(map_id, seed as u64, &packed)); }
    Ok(())
}

#[derive(serde::Deserialize)]
struct Slot {
    race: u8,
    team: u8,
    computer: bool,
    difficulty: u8,
    name: String,
}

#[wasm_bindgen]
pub fn command(player: u8, json: &str) -> Result<(), String> {
    game().queue_json(player, json)
}

#[wasm_bindgen]
pub fn step() {
    let g = game();
    k1_sim::ai::think_all(g);
    g.step();
}

#[wasm_bindgen]
pub fn snapshot_for(player: u8) -> Vec<u8> {
    snapshot(game(), player)
}

#[wasm_bindgen]
pub fn catalog() -> String {
    catalog_json()
}

#[wasm_bindgen]
pub fn frame() -> u32 {
    game().frame
}

#[wasm_bindgen]
pub fn checksum() -> u32 {
    (game().checksum() & 0xffff_ffff) as u32
}
