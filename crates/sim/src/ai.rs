use crate::data::*;
use crate::game::{Command, Game, Order};

pub fn think_all(game: &mut Game) {
    let n = game.players.len();
    for p in 0..n {
        if !game.players[p].computer || game.players[p].defeated { continue; }
        let period = match game.players[p].difficulty { 0 => 24, 1 => 12, _ => 8 };
        if game.frame % period == (p as u32 % period) {
            think(game, p as u8);
        }
    }
}

/// One think for a computer player. Called on a stagger so eight computers do not think on the same frame.
pub fn think(game: &mut Game, player: u8) {
    let Some(p) = game.players.get(player as usize) else { return };
    if p.defeated || !p.computer { return; }
    let difficulty = p.difficulty;
    let race = p.race;
    let minerals = p.minerals;
    let gas = p.gas;

    let workers: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && unit_def(u.kind).worker).map(|u| u.id).collect();
    let army: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && !unit_def(u.kind).worker && !unit_def(u.kind).building && !matches!(u.kind, Kind::Larva | Kind::Egg | Kind::Overlord | Kind::Observer)).map(|u| u.id).collect();
    let halls: Vec<u16> = game.units.iter().filter(|u| u.alive && u.complete && u.owner == player && is_townhall(u.kind)).map(|u| u.id).collect();

    // Workers gather.
    let mineral = game.units.iter().filter(|u| u.alive && u.kind == Kind::Mineral && u.carry > 0).min_by_key(|m| {
        let h = halls.first().and_then(|id| game.unit(*id));
        h.map(|h| {
            let dx = (m.x - h.x) as i64;
            let dy = (m.y - h.y) as i64;
            dx * dx + dy * dy
        }).unwrap_or(0)
    }).map(|m| m.id);
    if let Some(mid) = mineral {
        let idle: Vec<u16> = workers.iter().copied().filter(|id| game.unit(*id).map(|u| matches!(u.order, Order::Idle)).unwrap_or(false)).collect();
        if !idle.is_empty() {
            game.queue(player, Command::Gather { ids: idle, target: mid });
        }
    }

    // Gas workers once the extractor exists.
    if let Some(gas_b) = game.units.iter().find(|u| u.alive && u.complete && u.owner == player && matches!(u.kind, Kind::Refinery | Kind::Assimilator | Kind::Extractor)) {
        let gid = gas_b.id;
        let on_gas = workers.iter().filter(|id| game.unit(**id).map(|u| matches!(u.order, Order::Gather { patch } if patch == gid)).unwrap_or(false)).count();
        if on_gas < 3 {
            if let Some(wid) = workers.iter().copied().find(|id| game.unit(*id).map(|u| matches!(u.order, Order::Gather { .. } | Order::Idle)).unwrap_or(false)) {
                game.queue(player, Command::Gather { ids: vec![wid], target: gid });
            }
        }
    }

    let (used, cap) = game.supply(player);
    let supply_building = match race {
        Race::Terran => Kind::SupplyDepot,
        Race::Protoss => Kind::Pylon,
        Race::Zerg => Kind::Overlord,
    };
    let supply_pending = game.units.iter().any(|u| {
        u.alive && u.owner == player && (
            matches!(u.order, Order::BuildSite { kind, .. } if kind == supply_building)
            || (u.kind == Kind::Egg && u.morph_to == Some(Kind::Overlord))
            || (!u.complete && u.kind == supply_building)
        )
    });
    if cap - used < 6 && !supply_pending {
        if race == Race::Zerg {
            if minerals >= 100 {
                if let Some(h) = halls.first() {
                    game.queue(player, Command::Train { building: *h, kind: Kind::Overlord as u8 });
                }
            }
        } else if minerals >= 100 {
            if let Some(w) = workers.iter().copied().find(|id| game.unit(*id).map(|u| matches!(u.order, Order::Gather { .. } | Order::Idle | Order::Return)).unwrap_or(false)) {
                if let Some((tx, ty)) = build_spot(game, player, supply_building) {
                    game.queue(player, Command::Build { worker: w, kind: supply_building as u8, tx, ty });
                }
            }
        }
    }

    let worker_target = match difficulty { 0 => 10, 1 => 16, _ => 22 };
    if workers.len() < worker_target && minerals >= 50 {
        if let Some(h) = halls.first() {
            game.queue(player, Command::Train { building: *h, kind: worker_of(race) as u8 });
        }
    }

    // Tech and army, one spend per think.
    match race {
        Race::Terran => terran(game, player, difficulty, minerals, gas, &workers, &halls),
        Race::Protoss => protoss(game, player, difficulty, minerals, gas, &workers, &halls),
        Race::Zerg => zerg(game, player, difficulty, minerals, gas, &halls),
    }

    // Expand when saturated and safe.
    if workers.len() >= 14 && halls.len() < 2 && minerals >= 400 && difficulty > 0 {
        if let Some(w) = workers.first() {
            if let Some((tx, ty)) = expand_spot(game, player) {
                game.queue(player, Command::Build { worker: *w, kind: hall_of(race) as u8, tx, ty });
            }
        }
    }

    // Defend or attack.
    let threat = game.units.iter().any(|u| u.alive && u.owner != player && u.owner != 255 && !game.players.get(u.owner as usize).map(|p| p.team == game.players[player as usize].team).unwrap_or(false) && {
        let p = &game.players[player as usize];
        let dx = u.pixel_x_pub() - p.start_x;
        let dy = u.pixel_y_pub() - p.start_y;
        dx * dx + dy * dy < 280 * 280
    });
    let attack_at = match difficulty { 0 => 18, 1 => 12, _ => 8 };
    if threat && !army.is_empty() {
        let p = &game.players[player as usize];
        game.queue(player, Command::AttackMove { ids: army.clone(), x: p.start_x + 64, y: p.start_y + 64 });
    } else if army.len() >= attack_at {
        if let Some(target) = game.units.iter().find(|u| u.alive && u.owner != player && u.owner != 255 && unit_def(u.kind).building && !game.players.get(u.owner as usize).map(|p| p.team == game.players[player as usize].team).unwrap_or(true)) {
            game.queue(player, Command::AttackMove { ids: army, x: target.x / 256, y: target.y / 256 });
        }
    }

    // Casters spend energy when a target is in sight.
    cast_spells(game, player);
}

fn building_up(game: &Game, player: u8, kind: Kind) -> bool {
    game.units.iter().any(|u| u.alive && u.owner == player && u.kind == kind)
        || game.units.iter().any(|u| u.alive && u.owner == player && matches!(u.order, crate::game::Order::BuildSite { kind: k, .. } if k == kind))
}

fn terran(game: &mut Game, player: u8, difficulty: u8, minerals: i32, gas: i32, workers: &[u16], halls: &[u16]) {
    let has = |g: &Game, k: Kind| building_up(g, player, k);
    let complete = |g: &Game, k: Kind| g.units.iter().any(|u| u.alive && u.complete && u.owner == player && u.kind == k);
    if !has(game, Kind::Barracks) && minerals >= 150 {
        if let (Some(w), Some((tx, ty))) = (workers.first(), build_spot(game, player, Kind::Barracks)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::Barracks as u8, tx, ty });
        }
    }
    if complete(game, Kind::Barracks) && !has(game, Kind::Refinery) && minerals >= 100 {
        if let Some(w) = workers.first() {
            if let Some(g) = game.units.iter().find(|u| u.alive && u.kind == Kind::Geyser && u.inside == 0) {
                // Prefer a geyser near the start.
                let start = &game.players[player as usize];
                let g = game.units.iter().filter(|u| u.alive && u.kind == Kind::Geyser && u.inside == 0).min_by_key(|u| {
                    let dx = u.x / 256 - start.start_x;
                    let dy = u.y / 256 - start.start_y;
                    dx * dx + dy * dy
                }).unwrap_or(g);
                let tx = g.x / 256 / 32 - 1;
                let ty = g.y / 256 / 32;
                game.queue(player, Command::Build { worker: *w, kind: Kind::Refinery as u8, tx, ty });
            }
        }
    }
    if complete(game, Kind::Barracks) && minerals >= 50 {
        let barracks: Vec<u16> = game.units.iter().filter(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::Barracks && u.queue.len() < 3).map(|u| u.id).collect();
        for id in barracks {
            game.queue(player, Command::Train { building: id, kind: Kind::Marine as u8 });
        }
    }
    if difficulty > 0 && complete(game, Kind::Barracks) && !has(game, Kind::Factory) && minerals >= 200 && gas >= 100 {
        if let (Some(w), Some((tx, ty))) = (workers.first(), build_spot(game, player, Kind::Factory)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::Factory as u8, tx, ty });
        }
    }
    if complete(game, Kind::Factory) && minerals >= 150 && gas >= 100 {
        if let Some(b) = game.units.iter().find(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::Factory && u.queue.is_empty()) {
            game.queue(player, Command::Train { building: b.id, kind: Kind::SiegeTank as u8 });
        }
    }
    if complete(game, Kind::Factory) && !has(game, Kind::MachineShop) {
        if let Some(f) = game.units.iter().find(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::Factory) {
            let tx = f.x / 256 / 32 + 2;
            let ty = f.y / 256 / 32;
            if let Some(w) = workers.first() {
                game.queue(player, Command::Build { worker: *w, kind: Kind::MachineShop as u8, tx, ty });
            }
        }
    }
    if difficulty > 1 && complete(game, Kind::MachineShop) {
        if let Some(b) = game.units.iter().find(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::MachineShop && u.research.is_none()) {
            if game.players[player as usize].upgrades[Upgrade::SiegeTech as usize] == 0 {
                game.queue(player, Command::Research { building: b.id, upgrade: Upgrade::SiegeTech as u8 });
            }
        }
        let tanks: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && u.kind == Kind::SiegeTank).map(|u| u.id).collect();
        if !tanks.is_empty() && game.frame % 48 == 0 {
            game.queue(player, Command::Ability { ids: tanks, name: "siege".into(), target: 0, x: 0, y: 0 });
        }
    }
    let _ = halls;
}

fn protoss(game: &mut Game, player: u8, difficulty: u8, minerals: i32, gas: i32, workers: &[u16], halls: &[u16]) {
    let has = |g: &Game, k: Kind| building_up(g, player, k);
    let complete = |g: &Game, k: Kind| g.units.iter().any(|u| u.alive && u.complete && u.owner == player && u.kind == k);
    if !has(game, Kind::Pylon) && minerals >= 100 {
        if let (Some(w), Some((tx, ty))) = (workers.first(), build_spot(game, player, Kind::Pylon)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::Pylon as u8, tx, ty });
        }
    }
    if complete(game, Kind::Pylon) && !has(game, Kind::Gateway) && minerals >= 150 {
        if let (Some(w), Some((tx, ty))) = (workers.first(), build_spot(game, player, Kind::Gateway)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::Gateway as u8, tx, ty });
        }
    }
    if complete(game, Kind::Gateway) && minerals >= 100 {
        let gates: Vec<u16> = game.units.iter().filter(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::Gateway && u.queue.len() < 3).map(|u| u.id).collect();
        let kind = if difficulty > 0 && complete(game, Kind::CyberneticsCore) && gas >= 50 { Kind::Dragoon } else { Kind::Zealot };
        for id in gates {
            game.queue(player, Command::Train { building: id, kind: kind as u8 });
        }
    }
    if complete(game, Kind::Gateway) && !has(game, Kind::Assimilator) && minerals >= 100 {
        if let Some(w) = workers.first() {
            if let Some(g) = nearest_geyser(game, player) {
                let tx = g.0;
                let ty = g.1;
                game.queue(player, Command::Build { worker: *w, kind: Kind::Assimilator as u8, tx, ty });
            }
        }
    }
    if difficulty > 0 && complete(game, Kind::Gateway) && !has(game, Kind::CyberneticsCore) && minerals >= 200 {
        if let (Some(w), Some((tx, ty))) = (workers.first(), build_spot(game, player, Kind::CyberneticsCore)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::CyberneticsCore as u8, tx, ty });
        }
    }
    let _ = halls;
}

fn zerg(game: &mut Game, player: u8, difficulty: u8, minerals: i32, gas: i32, halls: &[u16]) {
    let has = |g: &Game, k: Kind| building_up(g, player, k);
    let complete = |g: &Game, k: Kind| g.units.iter().any(|u| u.alive && u.complete && u.owner == player && u.kind == k);
    if !has(game, Kind::SpawningPool) && minerals >= 200 {
        let drones: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && u.kind == Kind::Drone).map(|u| u.id).collect();
        if let (Some(w), Some((tx, ty))) = (drones.first(), build_spot(game, player, Kind::SpawningPool)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::SpawningPool as u8, tx, ty });
        }
    }
    if complete(game, Kind::SpawningPool) && minerals >= 50 {
        for h in halls {
            game.queue(player, Command::Train { building: *h, kind: Kind::Zergling as u8 });
        }
    }
    if complete(game, Kind::SpawningPool) && !has(game, Kind::Extractor) && minerals >= 50 {
        let drones: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && u.kind == Kind::Drone).map(|u| u.id).collect();
        if let (Some(w), Some((tx, ty))) = (drones.first(), nearest_geyser(game, player)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::Extractor as u8, tx, ty });
        }
    }
    if difficulty > 0 && complete(game, Kind::SpawningPool) && !has(game, Kind::HydraliskDen) && minerals >= 100 && gas >= 50 {
        let drones: Vec<u16> = game.units.iter().filter(|u| u.alive && u.owner == player && u.kind == Kind::Drone).map(|u| u.id).collect();
        if let (Some(w), Some((tx, ty))) = (drones.first(), build_spot(game, player, Kind::HydraliskDen)) {
            game.queue(player, Command::Build { worker: *w, kind: Kind::HydraliskDen as u8, tx, ty });
        }
    }
    if complete(game, Kind::HydraliskDen) && gas >= 25 && minerals >= 75 {
        if let Some(h) = halls.first() {
            game.queue(player, Command::Train { building: *h, kind: Kind::Hydralisk as u8 });
        }
    }
}

fn cast_spells(game: &mut Game, player: u8) {
    let casters: Vec<(u16, Kind, i32, i32)> = game.units.iter().filter(|u| u.alive && u.owner == player && u.energy > 75 * 256).map(|u| (u.id, u.kind, u.x / 256, u.y / 256)).collect();
    for (id, kind, x, y) in casters {
        let enemy = game.units.iter().find(|u| u.alive && u.owner != player && u.owner != 255 && {
            let dx = u.x / 256 - x;
            let dy = u.y / 256 - y;
            dx * dx + dy * dy < 180 * 180
        });
        let Some(e) = enemy else { continue };
        let (ex, ey, eid) = (e.x / 256, e.y / 256, e.id);
        let name = match kind {
            Kind::HighTemplar => "storm",
            Kind::ScienceVessel => "irradiate",
            Kind::Defiler => "plague",
            Kind::Queen => "ensnare",
            _ => continue,
        };
        game.queue(player, Command::Ability { ids: vec![id], name: name.into(), target: eid, x: ex, y: ey });
    }
}

fn build_spot(game: &Game, player: u8, kind: Kind) -> Option<(i32, i32)> {
    let p = &game.players[player as usize];
    let bx = p.start_x / 32;
    let by = p.start_y / 32;
    for r in 4..16 {
        for dy in -r..=r {
            for dx in -r..=r {
                let tx = bx + dx;
                let ty = by + dy + 4;
                if game.can_place(kind, tx, ty, player) {
                    return Some((tx, ty));
                }
            }
        }
    }
    None
}

fn expand_spot(game: &Game, player: u8) -> Option<(i32, i32)> {
    let hall = hall_of(game.players[player as usize].race);
    // Look for a mineral cluster away from the start.
    let start = &game.players[player as usize];
    let mut best: Option<(i32, i32, i32)> = None;
    for m in game.units.iter().filter(|u| u.alive && u.kind == Kind::Mineral) {
        let tx = m.x / 256 / 32;
        let ty = m.y / 256 / 32;
        let dx = tx - start.start_x / 32;
        let dy = ty - start.start_y / 32;
        let d = dx * dx + dy * dy;
        if d < 20 * 20 { continue; }
        if game.can_place(hall, tx - 6, ty - 2, player) {
            if best.map(|(_, _, bd)| d < bd).unwrap_or(true) {
                best = Some((tx - 6, ty - 2, d));
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}

fn nearest_geyser(game: &Game, player: u8) -> Option<(i32, i32)> {
    let start = &game.players[player as usize];
    game.units.iter().filter(|u| u.alive && u.kind == Kind::Geyser && u.inside == 0).min_by_key(|u| {
        let dx = u.x / 256 - start.start_x;
        let dy = u.y / 256 - start.start_y;
        dx * dx + dy * dy
    }).map(|g| (g.x / 256 / 32 - 1, g.y / 256 / 32))
}

trait Pix {
    fn pixel_x_pub(&self) -> i32;
    fn pixel_y_pub(&self) -> i32;
}
impl Pix for crate::game::Unit {
    fn pixel_x_pub(&self) -> i32 { self.x / 256 }
    fn pixel_y_pub(&self) -> i32 { self.y / 256 }
}
