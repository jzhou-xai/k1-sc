use crate::data::{unit_def, Kind};
use crate::game::Game;

/// Fog-filtered binary snapshot.
/// Header: magic u32, frame u32, player u8, minerals i32, gas i32, supply_used u16, supply_cap u16, unit_count u16, event_count u16, map_w u16, map_h u16
/// Unit: id u16, owner u8, kind u8, x i16, y i16, hp u16, shield u16, energy u8, flags u8
/// Fog: one byte per tile, 0 unseen, 1 explored, 2 visible
/// Events: kind u8, x i16, y i16, text len u8, text bytes
pub fn snapshot(game: &Game, player: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(4096);
    out.extend_from_slice(&0x314b_5343u32.to_le_bytes());
    out.extend_from_slice(&game.frame.to_le_bytes());
    out.push(player);
    let p = game.players.get(player as usize);
    let minerals = p.map(|p| p.minerals).unwrap_or(0);
    let gas = p.map(|p| p.gas).unwrap_or(0);
    out.extend_from_slice(&minerals.to_le_bytes());
    out.extend_from_slice(&gas.to_le_bytes());
    let (used, cap) = game.supply(player);
    out.extend_from_slice(&(used as u16).to_le_bytes());
    out.extend_from_slice(&(cap as u16).to_le_bytes());

    let mut visible = Vec::new();
    for u in &game.units {
        if !u.alive || u.inside != 0 { continue; }
        if u.owner == player || u.owner == 255 {
            visible.push(u);
            continue;
        }
        let seen = visible_tile(game, player, u.x / 256, u.y / 256);
        if !seen { continue; }
        if (u.cloaked || u.burrowed) && !detected(game, player, u.id) { continue; }
        visible.push(u);
    }
    out.extend_from_slice(&(visible.len() as u16).to_le_bytes());
    let events: Vec<_> = game.events.iter().filter(|e| e.player == player).collect();
    out.extend_from_slice(&(events.len() as u16).to_le_bytes());
    out.extend_from_slice(&(game.map.tiles_w as u16).to_le_bytes());
    out.extend_from_slice(&(game.map.tiles_h as u16).to_le_bytes());
    out.push(if game.over { 1 } else { 0 });
    out.push(game.winner.unwrap_or(255));
    out.push(game.players.get(player as usize).map(|p| p.race as u8).unwrap_or(0));

    for u in visible {
        let d = unit_def(u.kind);
        out.extend_from_slice(&u.id.to_le_bytes());
        out.push(u.owner);
        out.push(u.kind as u8);
        out.extend_from_slice(&((u.x / 256) as i16).to_le_bytes());
        out.extend_from_slice(&((u.y / 256) as i16).to_le_bytes());
        let hp = (u.hp / 256).clamp(0, 65535) as u16;
        let sh = (u.shield / 256).clamp(0, 65535) as u16;
        out.extend_from_slice(&hp.to_le_bytes());
        out.extend_from_slice(&sh.to_le_bytes());
        out.push(((u.energy / 256).clamp(0, 255)) as u8);
        let mut flags = 0u8;
        if u.cloaked { flags |= 1; }
        if u.burrowed { flags |= 2; }
        if u.kind == Kind::SiegeTankSieged { flags |= 4; }
        if !u.complete { flags |= 8; }
        if u.lifted || d.flyer { flags |= 16; }
        if u.carry > 0 { flags |= 32; }
        if u.halluc { flags |= 64; }
        if u.stim > 0 { flags |= 128; }
        out.push(flags);
        out.push(u.facing);
        let max_hp = d.hp.max(1) as u16;
        out.extend_from_slice(&max_hp.to_le_bytes());
    }
    if let Some(fog) = game.fog.get(player as usize) {
        out.extend_from_slice(fog);
    }
    // Creep bits, one byte per tile, only meaningful for rendering.
    for ty in 0..game.map.tiles_h {
        for tx in 0..game.map.tiles_w {
            out.push(if game.creep_at(tx, ty) { 1 } else { 0 });
        }
    }
    for e in events {
        out.push(e.kind);
        out.extend_from_slice(&(e.x as i16).to_le_bytes());
        out.extend_from_slice(&(e.y as i16).to_le_bytes());
        let bytes = e.text.as_bytes();
        let n = bytes.len().min(40) as u8;
        out.push(n);
        out.extend_from_slice(&bytes[..n as usize]);
    }
    out
}

fn visible_tile(game: &Game, player: u8, x: i32, y: i32) -> bool {
    let tx = x / 32;
    let ty = y / 32;
    if !game.map.in_bounds(tx, ty) { return false; }
    game.fog.get(player as usize).and_then(|f| f.get(game.map.idx(tx, ty))).copied().unwrap_or(0) == 2
}

fn detected(game: &Game, player: u8, id: u16) -> bool {
    let Some(u) = game.unit(id) else { return false };
    game.units.iter().any(|d| {
        d.alive && unit_def(d.kind).detector && d.owner != 255 && {
            let allied = d.owner == player || game.players.get(d.owner as usize).map(|p| p.team == game.players.get(player as usize).map(|q| q.team).unwrap_or(9)).unwrap_or(false);
            allied && {
                let dx = (d.x - u.x) as i64;
                let dy = (d.y - u.y) as i64;
                let r = (unit_def(d.kind).sight as i64) * 32 * 256;
                dx * dx + dy * dy <= r * r
            }
        }
    })
}

pub fn catalog_json() -> String {
    let mut kinds = Vec::new();
    for k in crate::data::ALL_KINDS {
        let d = unit_def(k);
        kinds.push(serde_json::json!({
            "id": k as u8,
            "name": d.name,
            "race": d.race as u8,
            "building": d.building,
            "worker": d.worker,
            "flyer": d.flyer,
            "minerals": d.minerals,
            "gas": d.gas,
            "hp": d.hp,
            "shield": d.shield,
            "supply": d.supply,
            "tw": d.tw,
            "th": d.th,
            "build": d.build,
        }));
    }
    serde_json::json!({ "kinds": kinds }).to_string()
}
