use crate::data::Race;

pub const TILE: i32 = 32;

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub height: u8,
    pub walk: bool,
    pub build: bool,
}

#[derive(Clone, Debug)]
pub struct Patch {
    pub tx: i32,
    pub ty: i32,
    pub amount: i32,
    pub geyser: bool,
}

#[derive(Clone, Debug)]
pub struct GameMap {
    pub id: String,
    pub name: String,
    pub tiles_w: i32,
    pub tiles_h: i32,
    pub tiles: Vec<Tile>,
    pub patches: Vec<Patch>,
    pub starts: Vec<(i32, i32)>,
    pub tileset: u8,
}

impl GameMap {
    pub fn idx(&self, tx: i32, ty: i32) -> usize {
        (ty * self.tiles_w + tx) as usize
    }
    pub fn in_bounds(&self, tx: i32, ty: i32) -> bool {
        tx >= 0 && ty >= 0 && tx < self.tiles_w && ty < self.tiles_h
    }
    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        if self.in_bounds(tx, ty) {
            self.tiles[self.idx(tx, ty)]
        } else {
            Tile { height: 2, walk: false, build: false }
        }
    }
    pub fn pixel_w(&self) -> i32 { self.tiles_w * TILE }
    pub fn pixel_h(&self) -> i32 { self.tiles_h * TILE }
}

pub struct MapInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub players: u8,
    pub blurb: &'static str,
}

pub const MAPS: &[MapInfo] = &[
    MapInfo { id: "ridge", name: "Ridge Crossing", players: 2, blurb: "Two mains, naturals, and a contested ridge." },
    MapInfo { id: "basins", name: "Twin Basins", players: 2, blurb: "Facing mains across a mineral-rich middle." },
    MapInfo { id: "triad", name: "Triad", players: 3, blurb: "Three starts around a shared center." },
    MapInfo { id: "crossroads", name: "Crossroads", players: 4, blurb: "Four corners and two roads to each neighbor." },
    MapInfo { id: "ashring", name: "Ash Ring", players: 8, blurb: "Eight starts on a ring around a shared center." },
];

pub fn map_info(id: &str) -> Option<&'static MapInfo> {
    MAPS.iter().find(|m| m.id == id)
}

pub fn load_map(id: &str) -> GameMap {
    match id {
        "basins" => gen_basins(),
        "triad" => gen_triad(),
        "crossroads" => gen_crossroads(),
        "ashring" => gen_ring(),
        _ => gen_ridge(),
    }
}

fn blank(w: i32, h: i32) -> Vec<Tile> {
    vec![Tile { height: 0, walk: true, build: true }; (w * h) as usize]
}

fn set_rect(map: &mut GameMap, x0: i32, y0: i32, x1: i32, y1: i32, height: u8, walk: bool, build: bool) {
    for y in y0..y1 {
        for x in x0..x1 {
            if map.in_bounds(x, y) {
                let i = map.idx(x, y);
                map.tiles[i] = Tile { height, walk, build };
            }
        }
    }
}

fn minerals_at(map: &mut GameMap, x: i32, y: i32, n: i32, amount: i32) {
    for i in 0..n {
        map.patches.push(Patch { tx: x + i, ty: y, amount, geyser: false });
    }
}

fn geyser_at(map: &mut GameMap, x: i32, y: i32) {
    map.patches.push(Patch { tx: x, ty: y, amount: 5000, geyser: true });
}

fn finish(mut map: GameMap) -> GameMap {
    // Resources block walking and building.
    let patches = map.patches.clone();
    for p in patches {
        let (w, h) = if p.geyser { (4, 2) } else { (1, 1) };
        for dy in 0..h {
            for dx in 0..w {
                let tx = p.tx + dx;
                let ty = p.ty + dy;
                if map.in_bounds(tx, ty) {
                    let i = map.idx(tx, ty);
                    map.tiles[i].walk = false;
                    map.tiles[i].build = false;
                }
            }
        }
    }
    map
}

fn gen_ridge() -> GameMap {
    let w = 96;
    let h = 96;
    let mut map = GameMap {
        id: "ridge".into(),
        name: "Ridge Crossing".into(),
        tiles_w: w,
        tiles_h: h,
        tiles: blank(w, h),
        patches: vec![],
        starts: vec![(12, 12), (84, 84)],
        tileset: 0,
    };
    // Central ridge, high ground, with two gaps.
    set_rect(&mut map, 40, 0, 56, 40, 1, true, true);
    set_rect(&mut map, 40, 56, 56, 96, 1, true, true);
    set_rect(&mut map, 0, 44, 40, 52, 1, false, false);
    set_rect(&mut map, 56, 44, 96, 52, 1, false, false);
    // Starts
    for &(sx, sy) in &[(8, 8), (78, 78)] {
        minerals_at(&mut map, sx, sy + 6, 8, 1500);
        geyser_at(&mut map, sx + 8, sy);
        // natural
        minerals_at(&mut map, sx + 10, sy + 16, 6, 1500);
        geyser_at(&mut map, sx + 16, sy + 14);
    }
    // Center minerals
    minerals_at(&mut map, 44, 46, 8, 1500);
    finish(map)
}

fn gen_basins() -> GameMap {
    let w = 96;
    let h = 64;
    let mut map = GameMap {
        id: "basins".into(),
        name: "Twin Basins".into(),
        tiles_w: w,
        tiles_h: h,
        tiles: blank(w, h),
        patches: vec![],
        starts: vec![(14, 32), (82, 32)],
        tileset: 1,
    };
    set_rect(&mut map, 0, 0, 96, 6, 1, false, false);
    set_rect(&mut map, 0, 58, 96, 64, 1, false, false);
    minerals_at(&mut map, 6, 28, 8, 1500);
    geyser_at(&mut map, 6, 36);
    minerals_at(&mut map, 82, 28, 8, 1500);
    geyser_at(&mut map, 82, 36);
    minerals_at(&mut map, 20, 18, 6, 1500);
    minerals_at(&mut map, 70, 40, 6, 1500);
    minerals_at(&mut map, 44, 30, 8, 1200);
    geyser_at(&mut map, 46, 22);
    finish(map)
}

fn gen_triad() -> GameMap {
    let w = 96;
    let h = 96;
    let mut map = GameMap {
        id: "triad".into(),
        name: "Triad".into(),
        tiles_w: w,
        tiles_h: h,
        tiles: blank(w, h),
        patches: vec![],
        starts: vec![(16, 16), (80, 16), (48, 80)],
        tileset: 0,
    };
    set_rect(&mut map, 42, 42, 54, 54, 1, true, true);
    let spots = [(10, 10), (74, 10), (42, 74)];
    for (sx, sy) in spots {
        minerals_at(&mut map, sx, sy + 6, 8, 1500);
        geyser_at(&mut map, sx + 8, sy);
    }
    minerals_at(&mut map, 44, 46, 6, 1500);
    finish(map)
}

fn gen_crossroads() -> GameMap {
    let w = 128;
    let h = 128;
    let mut map = GameMap {
        id: "crossroads".into(),
        name: "Crossroads".into(),
        tiles_w: w,
        tiles_h: h,
        tiles: blank(w, h),
        patches: vec![],
        starts: vec![(16, 16), (112, 16), (16, 112), (112, 112)],
        tileset: 1,
    };
    set_rect(&mut map, 56, 56, 72, 72, 1, true, true);
    set_rect(&mut map, 60, 0, 68, 48, 1, false, false);
    set_rect(&mut map, 60, 80, 68, 128, 1, false, false);
    let spots = [(10, 10), (106, 10), (10, 106), (106, 106)];
    for (sx, sy) in spots {
        minerals_at(&mut map, sx, sy + 6, 8, 1500);
        geyser_at(&mut map, sx + 8, sy);
        minerals_at(&mut map, sx + 14, sy + 14, 5, 1000);
    }
    minerals_at(&mut map, 60, 62, 8, 1500);
    finish(map)
}

fn gen_ring() -> GameMap {
    let w = 128;
    let h = 128;
    let mut map = GameMap {
        id: "ashring".into(),
        name: "Ash Ring".into(),
        tiles_w: w,
        tiles_h: h,
        tiles: blank(w, h),
        patches: vec![],
        starts: vec![],
        tileset: 2,
    };
    let starts = [
        (20, 20), (64, 14), (108, 20),
        (114, 64), (108, 108), (64, 114),
        (20, 108), (14, 64),
    ];
    for &(sx, sy) in &starts {
        map.starts.push((sx, sy));
        minerals_at(&mut map, sx - 4, sy + 5, 7, 1500);
        geyser_at(&mut map, (sx + 4).min(120), sy - 2);
    }
    set_rect(&mut map, 56, 56, 72, 72, 1, true, true);
    minerals_at(&mut map, 60, 62, 8, 1500);
    geyser_at(&mut map, 62, 54);
    finish(map)
}

pub fn default_race_start(_race: Race) {}
