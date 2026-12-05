use crate::data::*;
use crate::map::{load_map, GameMap, TILE};
use serde::Deserialize;

pub const FP: i32 = 256;
pub const MAX_PLAYERS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Idle,
    Move { x: i32, y: i32 },
    AttackMove { x: i32, y: i32 },
    Attack { target: u16 },
    Hold,
    Patrol { x: i32, y: i32, ox: i32, oy: i32 },
    Gather { patch: u16 },
    Return,
    BuildSite { kind: Kind, tx: i32, ty: i32 },
    Construct { site: u16 },
    Repair { target: u16 },
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: u16,
    pub owner: u8,
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub shield: i32,
    pub energy: i32,
    pub cooldown: u16,
    pub order: Order,
    pub path: Vec<(i32, i32)>,
    pub target: u16,
    pub timer: u16,
    pub carry: i16,
    pub carry_gas: bool,
    pub queue: Vec<Kind>,
    pub progress: u16,
    pub research: Option<Upgrade>,
    pub research_left: u16,
    pub larva: u8,
    pub larva_timer: u16,
    pub loaded: Vec<u16>,
    pub inside: u16,
    pub stim: u16,
    pub lockdown: u16,
    pub stasis: u16,
    pub storm: u16,
    pub plague: u16,
    pub irradiate: u16,
    pub ensnare: u16,
    pub flare: bool,
    pub cloaked: bool,
    pub burrowed: bool,
    pub lifted: bool,
    pub complete: bool,
    pub rally: Option<(i32, i32)>,
    pub scarabs: u8,
    pub mines: u8,
    pub morph_to: Option<Kind>,
    pub alive: bool,
    pub halluc: bool,
    pub facing: u8,
}

impl Unit {
    fn pixel_x(&self) -> i32 { self.x / FP }
    fn pixel_y(&self) -> i32 { self.y / FP }
}

#[derive(Clone, Debug)]
pub struct Player {
    pub race: Race,
    pub team: u8,
    pub minerals: i32,
    pub gas: i32,
    pub upgrades: [u8; UPGRADE_COUNT],
    pub defeated: bool,
    pub computer: bool,
    pub difficulty: u8,
    pub start_x: i32,
    pub start_y: i32,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub x: i32,
    pub y: i32,
    pub radius: i32,
    pub left: u16,
    pub kind: u8, // 0 storm, 1 swarm, 2 disruption, 3 ensnare visual
    pub owner: u8,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub player: u8,
    pub kind: u8,
    pub x: i32,
    pub y: i32,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "op")]
pub enum Command {
    #[serde(rename = "move")]
    Move { ids: Vec<u16>, x: i32, y: i32, #[serde(default)] q: bool },
    #[serde(rename = "amove")]
    AttackMove { ids: Vec<u16>, x: i32, y: i32 },
    #[serde(rename = "attack")]
    Attack { ids: Vec<u16>, target: u16 },
    #[serde(rename = "stop")]
    Stop { ids: Vec<u16> },
    #[serde(rename = "hold")]
    Hold { ids: Vec<u16> },
    #[serde(rename = "patrol")]
    Patrol { ids: Vec<u16>, x: i32, y: i32 },
    #[serde(rename = "gather")]
    Gather { ids: Vec<u16>, target: u16 },
    #[serde(rename = "return")]
    ReturnCargo { ids: Vec<u16> },
    #[serde(rename = "train")]
    Train { building: u16, kind: u8 },
    #[serde(rename = "build")]
    Build { worker: u16, kind: u8, tx: i32, ty: i32 },
    #[serde(rename = "cancel")]
    Cancel { building: u16 },
    #[serde(rename = "research")]
    Research { building: u16, upgrade: u8 },
    #[serde(rename = "rally")]
    Rally { building: u16, x: i32, y: i32 },
    #[serde(rename = "ability")]
    Ability { ids: Vec<u16>, name: String, target: u16, x: i32, y: i32 },
    #[serde(rename = "lift")]
    Lift { ids: Vec<u16> },
    #[serde(rename = "land")]
    Land { ids: Vec<u16>, tx: i32, ty: i32 },
    #[serde(rename = "load")]
    Load { transport: u16, ids: Vec<u16> },
    #[serde(rename = "unload")]
    Unload { transport: u16 },
    #[serde(rename = "repair")]
    Repair { ids: Vec<u16>, target: u16 },
    #[serde(rename = "morph")]
    Morph { ids: Vec<u16>, kind: u8 },
}

pub struct Game {
    pub frame: u32,
    pub seed: u64,
    pub map: GameMap,
    pub units: Vec<Unit>,
    pub players: Vec<Player>,
    pub fog: Vec<Vec<u8>>,
    pub fields: Vec<Field>,
    pub events: Vec<Event>,
    pub winner: Option<u8>,
    pub over: bool,
    next_id: u16,
    path_budget: i32,
    walk: Vec<u8>,
    walk_w: i32,
    walk_h: i32,
    creep: Vec<u8>,
    pending: Vec<(u8, Command)>,
    bins: Vec<Vec<u16>>,
    bin_w: i32,
}

impl Game {
    pub fn new(map_id: &str, seed: u64, slots: &[(Race, u8, bool, u8, String)]) -> Game {
        let map = load_map(map_id);
        let walk_w = map.tiles_w * 4;
        let walk_h = map.tiles_h * 4;
        let mut game = Game {
            frame: 0,
            seed: seed | 1,
            map,
            units: Vec::new(),
            players: Vec::new(),
            fog: Vec::new(),
            fields: Vec::new(),
            events: Vec::new(),
            winner: None,
            over: false,
            next_id: 1,
            path_budget: 0,
            walk: vec![1; (walk_w * walk_h) as usize],
            walk_w,
            walk_h,
            creep: vec![0; 0],
            pending: Vec::new(),
            bins: Vec::new(),
            bin_w: 1,
        };
        game.creep = vec![0; (game.map.tiles_w * game.map.tiles_h) as usize];
        game.rebuild_walk();
        let n = slots.len().min(MAX_PLAYERS).min(game.map.starts.len());
        for i in 0..n {
            let (mut race, team, computer, difficulty, name) = slots[i].clone();
            if race_is_random_placeholder(race) {
                race = match (seed.wrapping_add(i as u64 * 17)) % 3 {
                    0 => Race::Terran,
                    1 => Race::Protoss,
                    _ => Race::Zerg,
                };
            }
            let (sx, sy) = game.map.starts[i];
            game.players.push(Player {
                race,
                team,
                minerals: 50,
                gas: 0,
                upgrades: [0; UPGRADE_COUNT],
                defeated: false,
                computer,
                difficulty,
                start_x: sx * TILE,
                start_y: sy * TILE,
                name,
            });
            game.fog.push(vec![0; (game.map.tiles_w * game.map.tiles_h) as usize]);
            game.spawn_start(i as u8, race, sx, sy);
        }
        // Neutral resources
        let patches = game.map.patches.clone();
        for p in patches {
            let kind = if p.geyser { Kind::Geyser } else { Kind::Mineral };
            let id = game.spawn(255, kind, (p.tx * TILE + 16) * FP, (p.ty * TILE + 16) * FP);
            if let Some(u) = game.unit_mut(id) {
                u.carry = p.amount as i16;
                u.complete = true;
            }
        }
        game.recompute_fog();
        game
    }

    fn spawn_start(&mut self, owner: u8, race: Race, sx: i32, sy: i32) {
        let hall = hall_of(race);
        let hx = (sx * TILE + 64) * FP;
        let hy = (sy * TILE + 48) * FP;
        let hid = self.spawn(owner, hall, hx, hy);
        if let Some(u) = self.unit_mut(hid) {
            u.complete = true;
            u.larva = 3;
            u.larva_timer = 342;
        }
        self.stamp_building(hall, sx, sy, true);
        if race == Race::Zerg {
            self.spawn(owner, Kind::Overlord, hx, hy - 80 * FP);
            self.spread_creep(sx, sy, 8);
        }
        let worker = worker_of(race);
        for i in 0..4 {
            self.spawn(owner, worker, hx - 40 * FP + i * 20 * FP, hy + 70 * FP);
        }
    }

    pub fn queue(&mut self, player: u8, cmd: Command) {
        self.pending.push((player, cmd));
    }

    pub fn queue_json(&mut self, player: u8, json: &str) -> Result<(), String> {
        let cmd: Command = serde_json::from_str(json).map_err(|e| e.to_string())?;
        self.queue(player, cmd);
        Ok(())
    }

    pub fn step(&mut self) {
        if self.over {
            return;
        }
        self.events.clear();
        self.path_budget = 24;
        let cmds = std::mem::take(&mut self.pending);
        for (p, c) in cmds {
            self.apply(p, c);
        }
        self.tick_production();
        self.rebuild_bins();
        self.tick_orders();
        self.separate();
        self.rebuild_bins();
        self.tick_combat();
        self.tick_fields();
        self.tick_status();
        self.recompute_fog();
        self.check_end();
        self.frame += 1;
    }

    fn apply(&mut self, player: u8, cmd: Command) {
        if player as usize >= self.players.len() || self.players[player as usize].defeated {
            return;
        }
        match cmd {
            Command::Move { ids, x, y, .. } => self.order_point(player, &ids, Order::Move { x: x * FP, y: y * FP }),
            Command::AttackMove { ids, x, y } => self.order_point(player, &ids, Order::AttackMove { x: x * FP, y: y * FP }),
            Command::Attack { ids, target } => {
                for id in ids {
                    if self.owns_mobile(player, id) {
                        self.set_order(id, Order::Attack { target });
                    }
                }
            }
            Command::Stop { ids } => {
                for id in ids {
                    if self.owns(player, id) {
                        self.set_order(id, Order::Idle);
                        if let Some(u) = self.unit_mut(id) { u.path.clear(); }
                    }
                }
            }
            Command::Hold { ids } => self.order_point(player, &ids, Order::Hold),
            Command::Patrol { ids, x, y } => {
                for id in ids {
                    if self.owns_mobile(player, id) {
                        let (ox, oy) = self.unit(id).map(|u| (u.x, u.y)).unwrap_or((0, 0));
                        self.set_order(id, Order::Patrol { x: x * FP, y: y * FP, ox, oy });
                    }
                }
            }
            Command::Gather { ids, target } => {
                for id in ids {
                    let worker = self.unit(id).map(|u| unit_def(u.kind).worker && u.owner == player).unwrap_or(false);
                    if worker { self.set_order(id, Order::Gather { patch: target }); }
                }
            }
            Command::ReturnCargo { ids } => {
                for id in ids {
                    if self.unit(id).map(|u| u.owner == player && unit_def(u.kind).worker).unwrap_or(false) {
                        self.set_order(id, Order::Return);
                    }
                }
            }
            Command::Train { building, kind } => self.train(player, building, kind),
            Command::Build { worker, kind, tx, ty } => self.begin_build(player, worker, kind, tx, ty),
            Command::Cancel { building } => self.cancel(player, building),
            Command::Research { building, upgrade } => self.research(player, building, upgrade),
            Command::Rally { building, x, y } => {
                if self.unit(building).map(|u| u.owner == player && unit_def(u.kind).building).unwrap_or(false) {
                    if let Some(u) = self.unit_mut(building) { u.rally = Some((x * FP, y * FP)); }
                }
            }
            Command::Ability { ids, name, target, x, y } => self.ability(player, &ids, &name, target, x, y),
            Command::Lift { ids } => {
                for id in ids {
                    if let Some(u) = self.unit(id) {
                        if u.owner == player && u.complete && can_lift(u.kind) && !u.lifted {
                            let kind = u.kind;
                            let tx = u.pixel_x() / TILE;
                            let ty = u.pixel_y() / TILE;
                            if let Some(u) = self.unit_mut(id) { u.lifted = true; }
                            self.stamp_building(kind, tx - unit_def(kind).tw as i32 / 2, ty - unit_def(kind).th as i32 / 2, false);
                        }
                    }
                }
            }
            Command::Land { ids, tx, ty } => {
                for id in ids {
                    let ok = self.unit(id).map(|u| u.owner == player && u.lifted).unwrap_or(false);
                    if ok && self.can_place(self.unit(id).unwrap().kind, tx, ty, player) {
                        let kind = self.unit(id).unwrap().kind;
                        if let Some(u) = self.unit_mut(id) {
                            u.lifted = false;
                            u.x = (tx * TILE + unit_def(kind).tw as i32 * 16) * FP;
                            u.y = (ty * TILE + unit_def(kind).th as i32 * 16) * FP;
                        }
                        self.stamp_building(kind, tx, ty, true);
                    }
                }
            }
            Command::Load { transport, ids } => self.load(player, transport, &ids),
            Command::Unload { transport } => self.unload(player, transport),
            Command::Repair { ids, target } => {
                for id in ids {
                    if self.unit(id).map(|u| u.owner == player && u.kind == Kind::Scv).unwrap_or(false) {
                        self.set_order(id, Order::Repair { target });
                    }
                }
            }
            Command::Morph { ids, kind } => {
                let Some(kind) = Kind::from_u8(kind) else { return };
                for id in ids { self.morph(player, id, kind); }
            }
        }
    }

    fn order_point(&mut self, player: u8, ids: &[u16], order: Order) {
        for &id in ids {
            if self.owns_mobile(player, id) {
                self.set_order(id, order);
            }
        }
    }

    fn set_order(&mut self, id: u16, order: Order) {
        if let Some(u) = self.unit_mut(id) {
            u.order = order;
            u.path.clear();
            u.timer = 0;
        }
    }

    fn train(&mut self, player: u8, building: u16, kind_u: u8) {
        let dbg = false;
        let Some(kind) = Kind::from_u8(kind_u) else { return };
        let Some(b) = self.unit(building).cloned() else { if dbg { eprintln!("no building {building}"); } return };
        if b.owner != player || !b.complete || !b.alive { if dbg { eprintln!("reject building owner {} complete {} alive {}", b.owner, b.complete, b.alive); } return; }
        let prod = producer_of(kind);
        let hatch = matches!(b.kind, Kind::Hatchery | Kind::Lair | Kind::Hive);
        if prod != Some(b.kind) && !(hatch && prod == Some(Kind::Hatchery)) { if dbg { eprintln!("wrong producer {:?} for {:?}", b.kind, kind); } return; }
        if !self.tech_ok(player, kind) { if dbg { eprintln!("tech fail {:?}", kind); } return; }
        let d = unit_def(kind);
        if self.players[player as usize].minerals < d.minerals as i32 || self.players[player as usize].gas < d.gas as i32 { 
            self.note(player, 3, b.pixel_x(), b.pixel_y(), "Not enough resources");
            return;
        }
        let (mut used, cap) = self.supply(player);
        for b in &self.units {
            if !b.alive || b.owner != player { continue; }
            for q in &b.queue {
                used += unit_def(*q).supply as i32 * if *q == Kind::Zergling || *q == Kind::Scourge { 2 } else { 1 };
            }
        }
        let need = if kind == Kind::Zergling || kind == Kind::Scourge { d.supply as i32 * 2 } else { d.supply as i32 };
        if used + need > cap {
            if dbg { eprintln!("supply {used}+{need} > {cap}"); }
            self.note(player, 4, b.pixel_x(), b.pixel_y(), "Not enough supply");
            return;
        }
        if hatch {
            if b.larva == 0 || b.morph_to.is_some() { return; }
            self.players[player as usize].minerals -= d.minerals as i32;
            self.players[player as usize].gas -= d.gas as i32;
            let id = self.spawn(player, Kind::Egg, b.x, b.y + 40 * FP);
            if let Some(egg) = self.unit_mut(id) {
                egg.morph_to = Some(kind);
                egg.progress = d.build;
                egg.complete = false;
            }
            if let Some(h) = self.unit_mut(building) { h.larva -= 1; }
            return;
        }
        if b.queue.len() >= 5 { if dbg { eprintln!("queue full"); } return; }
        if dbg { eprintln!("train ok {:?} at frame {}", kind, self.frame); }
        self.players[player as usize].minerals -= d.minerals as i32;
        self.players[player as usize].gas -= d.gas as i32;
        if let Some(b) = self.unit_mut(building) {
            if b.queue.is_empty() { b.progress = d.build; }
            b.queue.push(kind);
        }
    }

    fn begin_build(&mut self, player: u8, worker: u16, kind_u: u8, tx: i32, ty: i32) {
        let Some(kind) = Kind::from_u8(kind_u) else { return };
        let Some(w) = self.unit(worker).cloned() else { return };
        if w.owner != player || !unit_def(w.kind).worker { return; }
        if unit_def(kind).race != self.players[player as usize].race { return; }
        if !unit_def(kind).building { return; }
        if !self.tech_ok(player, kind) { return; }
        if !self.can_place(kind, tx, ty, player) {
            self.note(player, 5, tx * TILE, ty * TILE, "Cannot build there");
            return;
        }
        let d = unit_def(kind);
        if self.players[player as usize].minerals < d.minerals as i32 || self.players[player as usize].gas < d.gas as i32 {
            self.note(player, 3, w.pixel_x(), w.pixel_y(), "Not enough minerals");
            return;
        }
        self.set_order(worker, Order::BuildSite { kind, tx, ty });
    }

    fn place_building(&mut self, player: u8, worker: u16, kind: Kind, tx: i32, ty: i32) {
        if !self.can_place(kind, tx, ty, player) { return; }
        let d = unit_def(kind);
        let p = &mut self.players[player as usize];
        if p.minerals < d.minerals as i32 || p.gas < d.gas as i32 { return; }
        p.minerals -= d.minerals as i32;
        p.gas -= d.gas as i32;
        let x = (tx * TILE + d.tw as i32 * 16) * FP;
        let y = (ty * TILE + d.th as i32 * 16) * FP;
        let id = self.spawn(player, kind, x, y);
        if let Some(b) = self.unit_mut(id) {
            b.complete = false;
            b.progress = d.build;
            b.hp = d.hp * FP / 10;
            b.shield = d.shield * FP / 10;
        }
        self.stamp_building(kind, tx, ty, true);
        let race = self.players[player as usize].race;
        if race == Race::Zerg {
            self.kill(worker, false);
        } else if race == Race::Terran {
            self.set_order(worker, Order::Construct { site: id });
        } else {
            self.set_order(worker, Order::Idle);
        }
        if kind == Kind::Refinery || kind == Kind::Assimilator || kind == Kind::Extractor {
            // Hide the geyser under the extractor.
            let gx = tx * TILE + 64;
            let gy = ty * TILE + 32;
            let ids: Vec<u16> = self.units.iter().filter(|u| u.alive && u.kind == Kind::Geyser && (u.pixel_x() - gx).abs() < 48 && (u.pixel_y() - gy).abs() < 40).map(|u| u.id).collect();
            for gid in ids {
                if let Some(g) = self.unit_mut(gid) { g.inside = id; }
                let amount = self.unit(gid).map(|g| g.carry).unwrap_or(5000);
                if let Some(b) = self.unit_mut(id) { b.carry = amount; }
            }
        }
    }

    fn cancel(&mut self, player: u8, building: u16) {
        let Some(b) = self.unit(building).cloned() else { return };
        if b.owner != player { return; }
        if !b.complete && unit_def(b.kind).building {
            let d = unit_def(b.kind);
            self.players[player as usize].minerals += d.minerals as i32 * 3 / 4;
            self.players[player as usize].gas += d.gas as i32 * 3 / 4;
            let tx = b.pixel_x() / TILE - d.tw as i32 / 2;
            let ty = b.pixel_y() / TILE - d.th as i32 / 2;
            self.stamp_building(b.kind, tx, ty, false);
            if self.players[player as usize].race == Race::Zerg {
                self.spawn(player, Kind::Drone, b.x, b.y);
            }
            self.kill(building, false);
            return;
        }
        if let Some(kind) = b.queue.first().copied() {
            let d = unit_def(kind);
            self.players[player as usize].minerals += d.minerals as i32;
            self.players[player as usize].gas += d.gas as i32;
            if let Some(b) = self.unit_mut(building) {
                b.queue.remove(0);
                if let Some(next) = b.queue.first() { b.progress = unit_def(*next).build; }
            }
        } else if b.research.is_some() {
            let up = b.research.unwrap();
            let level = self.players[player as usize].upgrades[up as usize] + 1;
            let (m, g, _) = upgrade_cost(up, level);
            self.players[player as usize].minerals += m as i32;
            self.players[player as usize].gas += g as i32;
            if let Some(b) = self.unit_mut(building) { b.research = None; b.research_left = 0; }
        }
    }

    fn research(&mut self, player: u8, building: u16, up_u: u8) {
        if up_u as usize >= UPGRADE_COUNT { return; }
        let up = ALL_UPGRADES[up_u as usize];
        let def = upgrade_def(up);
        let Some(b) = self.unit(building).cloned() else { return };
        if b.owner != player || !b.complete || b.research.is_some() { return; }
        let level = self.players[player as usize].upgrades[up as usize];
        if level >= def.max_level { return; }
        let building_ok = b.kind == def.building
            || (def.building == Kind::Lair && matches!(b.kind, Kind::Lair | Kind::Hive))
            || (def.building == Kind::Hatchery && matches!(b.kind, Kind::Hatchery | Kind::Lair | Kind::Hive))
            || (def.building == Kind::Spire && matches!(b.kind, Kind::Spire | Kind::GreaterSpire));
        if !building_ok { return; }
        if level >= 1 {
            if let Some(need) = def.needs_level2 {
                if !self.has_complete(player, need) && !(need == Kind::Lair && self.has_complete(player, Kind::Hive)) {
                    return;
                }
            }
        }
        let (m, g, frames) = upgrade_cost(up, level + 1);
        let p = &mut self.players[player as usize];
        if p.minerals < m as i32 || p.gas < g as i32 { return; }
        p.minerals -= m as i32;
        p.gas -= g as i32;
        if let Some(b) = self.unit_mut(building) {
            b.research = Some(up);
            b.research_left = frames;
        }
    }

    fn morph(&mut self, player: u8, id: u16, kind: Kind) {
        let Some(u) = self.unit(id).cloned() else { return };
        if u.owner != player || !u.complete { return; }
        let ok = match (u.kind, kind) {
            (Kind::Hydralisk, Kind::Lurker) => self.players[player as usize].upgrades[Upgrade::LurkerAspect as usize] > 0,
            (Kind::Mutalisk, Kind::Guardian) | (Kind::Mutalisk, Kind::Devourer) => self.has_complete(player, Kind::GreaterSpire) || self.has_complete(player, Kind::Hive),
            (Kind::Hatchery, Kind::Lair) => self.has_complete(player, Kind::SpawningPool),
            (Kind::Lair, Kind::Hive) => self.has_complete(player, Kind::QueensNest),
            (Kind::CreepColony, Kind::SunkenColony) | (Kind::CreepColony, Kind::SporeColony) => self.has_complete(player, Kind::SpawningPool),
            (Kind::Spire, Kind::GreaterSpire) => self.has_complete(player, Kind::Hive),
            (Kind::HighTemplar, Kind::Archon) | (Kind::DarkTemplar, Kind::DarkArchon) => true,
            _ => false,
        };
        if !ok { return; }
        if kind == Kind::Archon || kind == Kind::DarkArchon {
            // Merge needs a second templar. Handled by ability; morph on one unit is rejected.
            return;
        }
        let d = unit_def(kind);
        let extra_m = if matches!(u.kind, Kind::Hatchery | Kind::Lair | Kind::CreepColony | Kind::Spire | Kind::Mutalisk | Kind::Hydralisk) { d.minerals } else { d.minerals };
        let p = &mut self.players[player as usize];
        if p.minerals < extra_m as i32 || p.gas < d.gas as i32 { return; }
        p.minerals -= extra_m as i32;
        p.gas -= d.gas as i32;
        if let Some(u) = self.unit_mut(id) {
            u.morph_to = Some(kind);
            u.progress = d.build.max(1);
            u.complete = false;
        }
    }

    fn tick_production(&mut self) {
        let ids: Vec<u16> = self.units.iter().filter(|u| u.alive).map(|u| u.id).collect();
        for id in ids {
            let Some(u) = self.unit(id).cloned() else { continue };
            if u.morph_to.is_some() && u.progress > 0 {
                if let Some(u) = self.unit_mut(id) { u.progress -= 1; }
                if self.unit(id).map(|u| u.progress == 0).unwrap_or(false) {
                    let kind = self.unit(id).unwrap().morph_to.unwrap();
                    let owner = self.unit(id).unwrap().owner;
                    let (x, y) = (self.unit(id).unwrap().x, self.unit(id).unwrap().y);
                    if self.unit(id).unwrap().kind == Kind::Egg {
                        self.kill(id, false);
                        let nid = self.spawn(owner, kind, x, y);
                        self.send_rally_from_near(owner, nid, x, y);
                        if kind == Kind::Zergling || kind == Kind::Scourge {
                            self.spawn(owner, kind, x + 12 * FP, y);
                        }
                    } else if let Some(u) = self.unit_mut(id) {
                        let d = unit_def(kind);
                        u.kind = kind;
                        u.complete = true;
                        u.morph_to = None;
                        u.hp = d.hp * FP;
                        u.shield = d.shield * FP;
                        if matches!(kind, Kind::Lair | Kind::Hive) { u.larva = u.larva.max(1); }
                    }
                }
                continue;
            }
            if !unit_def(u.kind).building { continue; }
            if !u.complete {
                let terran = self.players.get(u.owner as usize).map(|p| p.race == Race::Terran).unwrap_or(false);
                let constructing = self.units.iter().any(|w| w.alive && matches!(w.order, Order::Construct { site } if site == id));
                if terran && !constructing { continue; }
                if let Some(b) = self.unit_mut(id) {
                    if b.progress > 0 { b.progress -= 1; }
                    let total = unit_def(b.kind).build.max(1);
                    let done = total - b.progress;
                    let d = unit_def(b.kind);
                    b.hp = (d.hp * FP / 10) + (d.hp * FP * 9 / 10) * done as i32 / total as i32;
                    if b.progress == 0 {
                        b.complete = true;
                        b.hp = d.hp * FP;
                        b.shield = d.shield * FP;
                        if matches!(b.kind, Kind::Hatchery) { b.larva = 1; b.larva_timer = 342; }
                        let owner = b.owner;
                        let kind = b.kind;
                        let px = b.pixel_x();
                        let py = b.pixel_y();
                        if matches!(kind, Kind::Hatchery | Kind::CreepColony) {
                            self.spread_creep(px / TILE, py / TILE, 9);
                        }
                        self.note(owner, 1, px, py, "Construction complete");
                    }
                }
                continue;
            }
            if !u.queue.is_empty() && !u.lifted && self.powered(id) {
                if let Some(b) = self.unit_mut(id) {
                    if b.progress > 0 { b.progress -= 1; }
                }
                if self.unit(id).map(|b| b.progress == 0).unwrap_or(false) {
                    let kind = self.unit(id).unwrap().queue[0];
                    let owner = self.unit(id).unwrap().owner;
                    let rally = self.unit(id).unwrap().rally;
                    if let Some(b) = self.unit_mut(id) {
                        b.queue.remove(0);
                        if let Some(next) = b.queue.first() { b.progress = unit_def(*next).build; }
                    }
                    let (x, y) = {
                        let b = self.unit(id).unwrap();
                        (b.x, b.y + (unit_def(b.kind).th as i32 * 16 + 20) * FP)
                    };
                    let nid = self.spawn(owner, kind, x, y);
                    if let Some((rx, ry)) = rally {
                        self.set_order(nid, Order::Move { x: rx, y: ry });
                    }
                    self.note(owner, 1, x / FP, y / FP, "Unit ready");
                }
            }
            if let Some(up) = u.research {
                if let Some(b) = self.unit_mut(id) {
                    if b.research_left > 0 { b.research_left -= 1; }
                }
                if self.unit(id).map(|b| b.research_left == 0).unwrap_or(false) {
                    let owner = u.owner;
                    self.players[owner as usize].upgrades[up as usize] += 1;
                    if let Some(b) = self.unit_mut(id) { b.research = None; }
                    self.note(owner, 1, u.pixel_x(), u.pixel_y(), "Upgrade complete");
                }
            }
            if matches!(u.kind, Kind::Hatchery | Kind::Lair | Kind::Hive) && u.complete {
                if let Some(b) = self.unit_mut(id) {
                    if b.larva < 3 {
                        if b.larva_timer > 0 { b.larva_timer -= 1; }
                        if b.larva_timer == 0 {
                            b.larva += 1;
                            b.larva_timer = 342;
                        }
                    }
                }
            }
        }
        // Creep slow spread
        if self.frame % 16 == 0 {
            let halls: Vec<(i32, i32)> = self.units.iter().filter(|u| u.alive && u.complete && matches!(u.kind, Kind::Hatchery | Kind::Lair | Kind::Hive | Kind::CreepColony)).map(|u| (u.pixel_x() / TILE, u.pixel_y() / TILE)).collect();
            for (x, y) in halls { self.spread_creep(x, y, 10); }
        }
    }

    fn send_rally_from_near(&mut self, owner: u8, nid: u16, x: i32, y: i32) {
        let rally = self.units.iter().find(|u| u.alive && u.owner == owner && matches!(u.kind, Kind::Hatchery | Kind::Lair | Kind::Hive) && (u.x - x).abs() < 200 * FP).and_then(|u| u.rally);
        if let Some((rx, ry)) = rally {
            self.set_order(nid, Order::Move { x: rx, y: ry });
        }
    }

    fn tick_orders(&mut self) {
        let ids: Vec<u16> = self.units.iter().filter(|u| u.alive && u.inside == 0 && !unit_def(u.kind).building).map(|u| u.id).collect();
        for id in ids {
            let Some(u) = self.unit(id).cloned() else { continue };
            if u.lockdown > 0 || u.stasis > 0 || u.storm > 0 { continue; }
            if u.kind == Kind::Larva || u.kind == Kind::Egg || u.burrowed { 
                if u.burrowed && !matches!(u.order, Order::Idle | Order::Hold) {
                    // unburrow on move orders is handled by ability; stay hidden
                }
                if u.kind == Kind::Larva || u.kind == Kind::Egg { continue; }
            }
            match u.order {
                Order::Idle | Order::Hold => {
                    if unit_def(u.kind).worker && matches!(u.order, Order::Idle) {
                        // idle workers stay put
                    }
                }
                Order::Move { x, y } => {
                    if self.arrived(id, x, y, 8) { self.set_order(id, Order::Idle); }
                    else { self.steer(id, x, y); }
                }
                Order::AttackMove { x, y } => {
                    if let Some(t) = self.acquire(id, 6 * 32) {
                        self.attack_target(id, t);
                    } else if self.arrived(id, x, y, 10) {
                        self.set_order(id, Order::Idle);
                    } else {
                        self.steer(id, x, y);
                    }
                }
                Order::Attack { target } => {
                    if !self.unit(target).map(|t| t.alive && t.inside == 0).unwrap_or(false) {
                        self.set_order(id, Order::Idle);
                    } else {
                        self.attack_target(id, target);
                    }
                }
                Order::Patrol { x, y, ox, oy } => {
                    if let Some(t) = self.acquire(id, 6 * 32) {
                        self.attack_target(id, t);
                    } else if self.arrived(id, x, y, 12) {
                        self.set_order(id, Order::Patrol { x: ox, y: oy, ox: x, oy: y });
                    } else {
                        self.steer(id, x, y);
                    }
                }
                Order::Gather { patch } => self.gather_tick(id, patch),
                Order::Return => self.return_tick(id),
                Order::BuildSite { kind, tx, ty } => {
                    let dest_x = (tx * TILE + unit_def(kind).tw as i32 * 16) * FP;
                    let dest_y = (ty * TILE + unit_def(kind).th as i32 * 16) * FP;
                    let reach = unit_def(kind).tw.max(unit_def(kind).th) as i32 * 16 + 24;
                    if self.arrived(id, dest_x, dest_y, reach) {
                        let owner = self.unit(id).unwrap().owner;
                        self.place_building(owner, id, kind, tx, ty);
                    } else {
                        self.steer(id, dest_x, dest_y);
                    }
                }
                Order::Construct { site } => {
                    let Some(b) = self.unit(site).cloned() else { self.set_order(id, Order::Idle); continue };
                    if !b.alive || b.complete { self.set_order(id, Order::Idle); continue; }
                    let reach = unit_def(b.kind).tw.max(unit_def(b.kind).th) as i32 * 16 + 24;
                    if !self.arrived(id, b.x, b.y, reach) { self.steer(id, b.x, b.y); }
                }
                Order::Repair { target } => {
                    let Some(t) = self.unit(target).cloned() else { self.set_order(id, Order::Idle); continue };
                    if !self.arrived(id, t.x, t.y, 20) { self.steer(id, t.x, t.y); }
                    else { self.repair_tick(id, target); }
                }
            }
            // Auto gather if worker idle and carrying nothing? No, original does not.
            if unit_def(self.unit(id).map(|u| u.kind).unwrap_or(Kind::Marine)).worker {
                if let Some(u) = self.unit(id) {
                    if matches!(u.order, Order::Idle) && u.carry > 0 {
                        self.set_order(id, Order::Return);
                    }
                }
            }
        }
        // Lifted buildings can be ordered to move.
        let lifted: Vec<u16> = self.units.iter().filter(|u| u.alive && u.lifted).map(|u| u.id).collect();
        for id in lifted {
            if let Some(Order::Move { x, y }) = self.unit(id).map(|u| u.order) {
                self.steer_air(id, x, y);
            }
        }
    }

    fn gather_tick(&mut self, id: u16, patch: u16) {
        let Some(p) = self.unit(patch).cloned() else {
            // find nearest mineral
            if let Some(n) = self.nearest_mineral(id) { self.set_order(id, Order::Gather { patch: n }); }
            else { self.set_order(id, Order::Idle); }
            return;
        };
        if !p.alive { self.set_order(id, Order::Idle); return; }
        let gas = p.kind == Kind::Geyser || matches!(p.kind, Kind::Refinery | Kind::Assimilator | Kind::Extractor);
        if gas && p.kind == Kind::Geyser {
            // redirect to extractor if present
            if let Some(ex) = self.units.iter().find(|u| u.alive && u.complete && matches!(u.kind, Kind::Refinery | Kind::Assimilator | Kind::Extractor) && (u.x - p.x).abs() < 80 * FP && (u.y - p.y).abs() < 80 * FP) {
                let eid = ex.id;
                self.set_order(id, Order::Gather { patch: eid });
            }
            return;
        }
        let (px, py) = (p.x, p.y);
        if self.unit(id).map(|u| u.timer > 0).unwrap_or(false) {
            if let Some(u) = self.unit_mut(id) { u.timer -= 1; }
            if self.unit(id).map(|u| u.timer == 0).unwrap_or(false) {
                let take = if gas {
                    let left = self.unit(patch).map(|g| g.carry).unwrap_or(0);
                    if left > 0 { 8 } else { 2 }
                } else {
                    self.unit(patch).map(|m| m.carry.min(8)).unwrap_or(0)
                };
                if take <= 0 {
                    self.kill(patch, false);
                    self.set_order(id, Order::Idle);
                    return;
                }
                if let Some(m) = self.unit_mut(patch) {
                    if !gas { m.carry -= take; }
                    else if m.carry > 0 { m.carry = (m.carry - 8).max(0); }
                }
                if !gas && self.unit(patch).map(|m| m.carry <= 0).unwrap_or(false) {
                    self.kill(patch, false);
                }
                if let Some(u) = self.unit_mut(id) {
                    u.carry = take;
                    u.carry_gas = gas;
                    u.order = Order::Return;
                }
            }
            return;
        }
        if self.arrived(id, px, py, 40) {
            if let Some(u) = self.unit_mut(id) { u.timer = if gas { 37 } else { 80 }; }
        } else {
            self.steer(id, px, py);
        }
    }

    fn return_tick(&mut self, id: u16) {
        let Some(u) = self.unit(id).cloned() else { return };
        let hall = self.units.iter().filter(|h| h.alive && h.complete && h.owner == u.owner && is_townhall(h.kind)).min_by_key(|h| dist2(h.x, h.y, u.x, u.y));
        let Some(h) = hall.cloned() else { self.set_order(id, Order::Idle); return };
        if self.arrived(id, h.x, h.y, 78) {
            let owner = u.owner;
            if u.carry_gas { self.players[owner as usize].gas += u.carry as i32; }
            else { self.players[owner as usize].minerals += u.carry as i32; }
            if let Some(w) = self.unit_mut(id) { w.carry = 0; }
            // resume nearest resource of the same type if we remember? Workers in BW resume. We'll resume nearest mineral.
            if let Some(n) = self.nearest_mineral(id) {
                self.set_order(id, Order::Gather { patch: n });
            } else {
                self.set_order(id, Order::Idle);
            }
        } else {
            self.steer(id, h.x, h.y);
        }
    }

    fn repair_tick(&mut self, id: u16, target: u16) {
        let owner = self.unit(id).map(|u| u.owner).unwrap_or(0);
        let Some(t) = self.unit(target).cloned() else { return };
        let d = unit_def(t.kind);
        if t.hp >= d.hp * FP { self.set_order(id, Order::Idle); return; }
        if self.players[owner as usize].minerals <= 0 { return; }
        // Repair restores HP and costs a fraction of the build cost.
        if self.frame % 4 == 0 {
            self.players[owner as usize].minerals -= 1;
            if let Some(t) = self.unit_mut(target) {
                t.hp = (t.hp + 8 * FP).min(d.hp * FP);
            }
        }
    }

    fn attack_target(&mut self, id: u16, target: u16) {
        let Some(a) = self.unit(id).cloned() else { return };
        let Some(t) = self.unit(target).cloned() else { return };
        let weapon = self.weapon_for(&a, &t);
        let Some(w) = weapon else { return };
        let range = self.range_of(&a, &w);
        let d = dist(a.x, a.y, t.x, t.y) / FP;
        if d <= range + 8 {
            if a.cooldown == 0 && !a.lifted {
                self.fire(id, target, w);
            }
        } else if !matches!(a.order, Order::Hold) && a.kind != Kind::SiegeTankSieged && a.kind != Kind::Lurker {
            self.steer(id, t.x, t.y);
        }
    }

    fn fire(&mut self, id: u16, target: u16, w: Weapon) {
        let owner = self.unit(id).map(|u| u.owner).unwrap_or(0);
        let up = self.attack_level(owner, self.unit(id).map(|u| u.kind).unwrap_or(Kind::Marine), w.air && !w.ground);
        let dmg = w.damage + w.bonus * up as i16;
        let cd = self.cooldown_of(id, w.cooldown);
        if let Some(u) = self.unit_mut(id) { u.cooldown = cd; u.target = target; }
        let hits = w.hits.max(1);
        for _ in 0..hits {
            self.apply_damage(target, dmg, w.dtype, false);
        }
        match w.splash {
            Splash::None => {}
            Splash::Radial { r1, r2, friendly } => {
                let (tx, ty) = self.unit(target).map(|t| (t.x, t.y)).unwrap_or((0, 0));
                let victims: Vec<u16> = self.units.iter().filter(|u| u.alive && u.inside == 0 && u.id != target && u.owner != 255).map(|u| u.id).collect();
                for vid in victims {
                    let Some(v) = self.unit(vid) else { continue };
                    if !friendly && v.owner == owner { continue; }
                    let dd = dist(v.x, v.y, tx, ty) / FP;
                    let frac = if dd <= r1 as i32 { 2 } else if dd <= r2 as i32 { 1 } else { continue };
                    let sd = if frac == 2 { dmg / 2 } else { dmg / 4 };
                    if sd > 0 { self.apply_damage(vid, sd, w.dtype, true); }
                }
            }
            Splash::Line { length } => {
                let (ax, ay) = self.unit(id).map(|u| (u.x, u.y)).unwrap_or((0, 0));
                let (tx, ty) = self.unit(target).map(|t| (t.x, t.y)).unwrap_or((0, 0));
                let victims: Vec<u16> = self.units.iter().filter(|u| u.alive && u.id != target && u.owner != owner && u.owner != 255 && !unit_def(u.kind).flyer).map(|u| u.id).collect();
                for vid in victims {
                    let Some(v) = self.unit(vid) else { continue };
                    if point_seg_dist(v.x, v.y, ax, ay, tx, ty) < 16 * FP && dist(ax, ay, v.x, v.y) < (length as i32 + 16) * FP {
                        self.apply_damage(vid, dmg, w.dtype, true);
                    }
                }
            }
            Splash::Bounce => {
                let mut prev = target;
                let mut dmg_b = dmg / 3;
                for _ in 0..2 {
                    let (px, py) = self.unit(prev).map(|u| (u.x, u.y)).unwrap_or((0, 0));
                    let next = self.units.iter().filter(|u| u.alive && u.id != prev && u.owner != owner && u.owner != 255 && dist(u.x, u.y, px, py) < 96 * FP).min_by_key(|u| dist2(u.x, u.y, px, py)).map(|u| u.id);
                    let Some(n) = next else { break };
                    self.apply_damage(n, dmg_b.max(1), w.dtype, true);
                    prev = n;
                    dmg_b /= 3;
                }
            }
        }
        if self.unit(id).map(|u| u.kind == Kind::Scourge || u.kind == Kind::InfestedTerran || u.kind == Kind::SpiderMine).unwrap_or(false) {
            self.kill(id, true);
        }
        let (tx, ty) = self.unit(target).map(|t| (t.pixel_x(), t.pixel_y())).unwrap_or((0, 0));
        let towner = self.unit(target).map(|t| t.owner).unwrap_or(0);
        if towner != 255 && towner != owner {
            self.note(towner, 2, tx, ty, "Under attack");
        }
    }

    pub fn apply_damage(&mut self, id: u16, damage: i16, dtype: Dmg, splash: bool) {
        let Some(u) = self.unit(id).cloned() else { return };
        if !u.alive || u.stasis > 0 || u.owner == 255 { return; }
        let d = unit_def(u.kind);
        let mut dmg = damage as i32; // whole points, converted after
        if splash {
            // splash fraction already applied by caller for radial; still run armor
        }
        let armor = d.armor as i32 + self.armor_level(u.owner, u.kind) as i32 + if u.kind == Kind::Ultralisk { 2 * self.players.get(u.owner as usize).map(|p| p.upgrades[Upgrade::Chitinous as usize]).unwrap_or(0) as i32 } else { 0 };
        let shield_armor = self.players.get(u.owner as usize).map(|p| p.upgrades[Upgrade::PlasmaShields as usize]).unwrap_or(0) as i32;
        let mut left = dmg;
        if u.shield > 0 && d.shield > 0 {
            let sd = (left - shield_armor).max(1).max(0);
            let sd = if left - shield_armor < 1 { 1 } else { left - shield_armor }; // min not applied to shields the same way; keep at least something only if damage remains
            let _ = sd;
            let dealt = (left - shield_armor).max(0);
            let dealt_fp = dealt * FP;
            if let Some(u) = self.unit_mut(id) {
                if u.shield >= dealt_fp {
                    u.shield -= dealt_fp;
                    left = 0;
                } else {
                    left = dealt - u.shield / FP;
                    u.shield = 0;
                }
            }
        }
        if left <= 0 { 
            if self.unit(id).map(|u| u.hp <= 0).unwrap_or(false) { self.kill(id, true); }
            return;
        }
        let mut hp_dmg = if dtype == Dmg::Spell { left } else { (left - armor).max(0) };
        if dtype != Dmg::Spell {
            let mult = match (dtype, d.size) {
                (Dmg::Explosive, Size::Small) => 128,
                (Dmg::Explosive, Size::Medium) => 192,
                (Dmg::Concussive, Size::Medium) => 128,
                (Dmg::Concussive, Size::Large) => 64,
                _ => 256,
            };
            hp_dmg = hp_dmg * mult / 256;
            if hp_dmg * 2 < 1 { hp_dmg = 0; }
            // minimum 0.5
            let mut fp = hp_dmg * FP;
            if fp < FP / 2 { fp = FP / 2; }
            if let Some(u) = self.unit_mut(id) {
                u.hp -= fp;
                if u.hp <= 0 { self.kill(id, true); }
            }
            return;
        }
        let mut fp = hp_dmg * FP;
        if fp < FP / 2 { fp = FP / 2; }
        if let Some(u) = self.unit_mut(id) {
            u.hp -= fp;
            if u.hp <= 0 { self.kill(id, true); }
        }
    }

    fn tick_combat(&mut self) {
        let ids: Vec<u16> = self.units.iter().filter(|u| u.alive && u.inside == 0).map(|u| u.id).collect();
        for id in ids {
            if let Some(u) = self.unit_mut(id) {
                if u.cooldown > 0 { u.cooldown -= 1; }
            }
            let Some(u) = self.unit(id).cloned() else { continue };
            if u.owner == 255 || u.lockdown > 0 || u.stasis > 0 { continue; }
            let weaponish = unit_def(u.kind).ground.damage > 0 || unit_def(u.kind).air.damage > 0;
            if !weaponish { 
                if u.kind == Kind::Medic { self.medic_heal(id); }
                continue;
            }
            if matches!(u.order, Order::Hold | Order::Idle | Order::AttackMove { .. } | Order::Patrol { .. }) || unit_def(u.kind).building {
                if let Some(t) = self.acquire(id, 7 * 32) {
                    if u.cooldown == 0 {
                        self.attack_target(id, t);
                    }
                }
            }
            // Carriers launch interceptors abstractly: if carrier has cooldown 0 and enemy in range, fire interceptor weapon.
            if u.kind == Kind::Carrier && u.cooldown == 0 {
                if let Some(t) = self.acquire(id, 8 * 32) {
                    let cap = if self.players[u.owner as usize].upgrades[Upgrade::CarrierCapacity as usize] > 0 { 8 } else { 4 };
                    let w = Weapon { damage: 6, hits: 1, dtype: Dmg::Normal, cooldown: 30, range: 8 * 32, bonus: 1, splash: Splash::None, air: true, ground: true };
                    let _ = cap;
                    self.fire(id, t, w);
                }
            }
            if u.kind == Kind::Reaver && u.cooldown == 0 && u.scarabs > 0 {
                if let Some(t) = self.acquire(id, 8 * 32) {
                    if self.unit(t).map(|v| !unit_def(v.kind).flyer).unwrap_or(false) {
                        let bonus = if self.players[u.owner as usize].upgrades[Upgrade::ScarabDamage as usize] > 0 { 25 } else { 0 };
                        let w = Weapon { damage: 100 + bonus, hits: 1, dtype: Dmg::Normal, cooldown: 60, range: 8 * 32, bonus: 0, splash: Splash::Radial { r1: 30, r2: 60, friendly: true }, air: false, ground: true };
                        if let Some(r) = self.unit_mut(id) { r.scarabs -= 1; }
                        self.fire(id, t, w);
                    }
                }
            }
            if u.kind == Kind::Reaver {
                let cap = if self.players[u.owner as usize].upgrades[Upgrade::ReaverCapacity as usize] > 0 { 10 } else { 5 };
                if u.scarabs < cap && self.frame % 70 == 0 && self.players[u.owner as usize].minerals >= 15 {
                    self.players[u.owner as usize].minerals -= 15;
                    if let Some(r) = self.unit_mut(id) { r.scarabs += 1; }
                }
            }
        }
    }

    fn medic_heal(&mut self, id: u16) {
        let Some(m) = self.unit(id).cloned() else { return };
        if m.energy < FP { return; }
        let target = self.units.iter().filter(|u| u.alive && u.owner == m.owner && unit_def(u.kind).bio && u.hp < unit_def(u.kind).hp * FP && dist(u.x, u.y, m.x, m.y) < 64 * FP).min_by_key(|u| dist2(u.x, u.y, m.x, m.y)).map(|u| u.id);
        if let Some(t) = target {
            if let Some(u) = self.unit_mut(t) {
                let max = unit_def(u.kind).hp * FP;
                u.hp = (u.hp + FP / 2).min(max);
            }
            if let Some(med) = self.unit_mut(id) { med.energy -= FP / 2; }
        }
    }

    fn acquire(&self, id: u16, range: i32) -> Option<u16> {
        let a = self.unit(id)?;
        let d = unit_def(a.kind);
        let mut best: Option<(i32, u16)> = None;
        let cell = 96;
        let cx = a.pixel_x() / cell;
        let cy = a.pixel_y() / cell;
        let reach = (range / cell) + 1;
        let mut candidates: Vec<u16> = Vec::new();
        if self.bins.is_empty() {
            candidates.extend(self.units.iter().map(|u| u.id));
        } else {
            for oy in -reach..=reach {
                for ox in -reach..=reach {
                    let x = cx + ox;
                    let y = cy + oy;
                    if x < 0 || y < 0 || x >= self.bin_w { continue; }
                    let i = (y * self.bin_w + x) as usize;
                    if let Some(bin) = self.bins.get(i) { candidates.extend_from_slice(bin); }
                }
            }
        }
        for id in candidates {
            let Some(u) = self.unit(id) else { continue };
            if self.allied(a.owner, u.owner) { continue; }
            if u.burrowed || u.cloaked {
                if !self.detected_by(a.owner, u) { continue; }
            }
            if !self.visible_to(a.owner, u.pixel_x(), u.pixel_y()) && !unit_def(a.kind).building { continue; }
            let flyer = unit_def(u.kind).flyer || u.lifted;
            let can = if flyer { d.air.damage > 0 || a.kind == Kind::Carrier } else { d.ground.damage > 0 || a.kind == Kind::Reaver || a.kind == Kind::Carrier };
            if !can { continue; }
            let dd = dist(a.x, a.y, u.x, u.y) / FP;
            if dd > range { continue; }
            if best.map(|(bd, _)| dd < bd).unwrap_or(true) {
                best = Some((dd, u.id));
            }
        }
        best.map(|(_, id)| id)
    }

    fn tick_fields(&mut self) {
        let fields = self.fields.clone();
        self.fields.clear();
        for mut f in fields {
            if f.left == 0 { continue; }
            f.left -= 1;
            let victims: Vec<u16> = self.units.iter().filter(|u| u.alive && u.owner != 255 && dist(u.x, u.y, f.x, f.y) <= f.radius * FP).map(|u| u.id).collect();
            for id in victims {
                match f.kind {
                    0 => {
                        // storm: 112 damage over 50 frames ~ 2.24 per frame, spell
                        if self.frame % 2 == 0 { self.apply_damage(id, 2, Dmg::Spell, false); }
                    }
                    1 => { /* dark swarm: ranged attacks into it miss. Stored and checked in fire path via field query. */ }
                    2 => { /* disruption web: cannot attack. Checked in cooldown path by setting a short flag via storm timer reuse? Use flare-like: we set lockdown briefly. */ 
                        if let Some(u) = self.unit_mut(id) { u.lockdown = u.lockdown.max(2); }
                    }
                    _ => {}
                }
            }
            if f.left > 0 { self.fields.push(f); }
        }
    }

    fn tick_status(&mut self) {
        let ids: Vec<u16> = self.units.iter().filter(|u| u.alive).map(|u| u.id).collect();
        for id in ids {
            let Some(u) = self.unit(id).cloned() else { continue };
            let d = unit_def(u.kind);
            if let Some(u) = self.unit_mut(id) {
                if u.stim > 0 { u.stim -= 1; }
                if u.lockdown > 0 { u.lockdown -= 1; }
                if u.stasis > 0 { u.stasis -= 1; }
                if u.ensnare > 0 { u.ensnare -= 1; }
                if u.storm > 0 { u.storm -= 1; }
                if d.shield > 0 && u.shield < d.shield * FP && u.complete {
                    u.shield = (u.shield + 7).min(d.shield * FP);
                }
                if d.race == Race::Zerg && u.owner != 255 && u.hp < d.hp * FP && u.hp > 0 {
                    u.hp = (u.hp + 4).min(d.hp * FP);
                }
                if d.caster && u.energy < self_energy_cap(u.kind, false) {
                    u.energy = (u.energy + 8).min(200 * FP);
                }
                if u.cloaked {
                    u.energy -= 10; // about 0.9 energy per second at 24 fps: 0.93*256/24 ≈ 10
                    if u.energy <= 0 { u.cloaked = false; u.energy = 0; }
                }
            }
            if u.plague > 0 {
                if let Some(u) = self.unit_mut(id) { u.plague -= 1; }
                if self.unit(id).map(|u| u.hp > FP).unwrap_or(false) {
                    self.apply_damage(id, 1, Dmg::Spell, false);
                    if let Some(u) = self.unit_mut(id) { if u.hp < FP { u.hp = FP; } }
                }
            }
            if u.irradiate > 0 {
                if let Some(u) = self.unit_mut(id) { u.irradiate -= 1; }
                self.apply_damage(id, 1, Dmg::Spell, false);
                let (x, y, owner) = self.unit(id).map(|u| (u.x, u.y, u.owner)).unwrap_or((0, 0, 0));
                let near: Vec<u16> = self.units.iter().filter(|v| v.alive && v.id != id && unit_def(v.kind).bio && dist(v.x, v.y, x, y) < 48 * FP).map(|v| v.id).collect();
                let _ = owner;
                for vid in near { self.apply_damage(vid, 1, Dmg::Spell, false); }
            }
            // Terran burn
            if d.building && d.race == Race::Terran && u.complete && u.hp > 0 && u.hp * 3 <= d.hp * FP {
                if let Some(b) = self.unit_mut(id) {
                    b.hp -= 20; // 20/256 per frame
                    if b.hp <= 0 { self.kill(id, true); }
                }
            }
        }
    }

    fn ability(&mut self, player: u8, ids: &[u16], name: &str, target: u16, x: i32, y: i32) {
        let ups = self.players[player as usize].upgrades;
        for &id in ids {
            let Some(u) = self.unit(id).cloned() else { continue };
            if u.owner != player || !u.alive { continue; }
            match name {
                "stim" if matches!(u.kind, Kind::Marine | Kind::Firebat) && ups[Upgrade::Stim as usize] > 0 && u.hp > 10 * FP => {
                    if let Some(u) = self.unit_mut(id) { u.stim = 300; u.hp -= 10 * FP; }
                }
                "siege" if u.kind == Kind::SiegeTank && ups[Upgrade::SiegeTech as usize] > 0 => {
                    if let Some(u) = self.unit_mut(id) { u.kind = Kind::SiegeTankSieged; u.order = Order::Hold; }
                }
                "unsiege" if u.kind == Kind::SiegeTankSieged => {
                    if let Some(u) = self.unit_mut(id) { u.kind = Kind::SiegeTank; }
                }
                "cloak" if matches!(u.kind, Kind::Ghost | Kind::Wraith) && u.energy >= 25 * FP => {
                    let ok = if u.kind == Kind::Ghost { ups[Upgrade::CloakGhost as usize] > 0 } else { ups[Upgrade::CloakWraith as usize] > 0 };
                    if ok { if let Some(u) = self.unit_mut(id) { u.cloaked = !u.cloaked; if u.cloaked { u.energy -= 25 * FP; } } }
                }
                "burrow" if ups[Upgrade::Burrow as usize] > 0 && matches!(u.kind, Kind::Drone | Kind::Zergling | Kind::Hydralisk | Kind::Defiler | Kind::Lurker | Kind::InfestedTerran) => {
                    if let Some(u) = self.unit_mut(id) { u.burrowed = !u.burrowed; }
                }
                "mine" if u.kind == Kind::Vulture && u.mines > 0 && ups[Upgrade::SpiderMines as usize] > 0 => {
                    let (mx, my) = (u.x, u.y);
                    if let Some(v) = self.unit_mut(id) { v.mines -= 1; }
                    let mid = self.spawn(player, Kind::SpiderMine, mx, my);
                    if let Some(m) = self.unit_mut(mid) { m.burrowed = true; }
                }
                "lockdown" if u.kind == Kind::Ghost && ups[Upgrade::Lockdown as usize] > 0 && u.energy >= 100 * FP => {
                    if let Some(t) = self.unit(target) {
                        if unit_def(t.kind).mech && !unit_def(t.kind).building {
                            if let Some(t) = self.unit_mut(target) { t.lockdown = 1428; }
                            if let Some(g) = self.unit_mut(id) { g.energy -= 100 * FP; }
                        }
                    }
                }
                "irradiate" if u.kind == Kind::ScienceVessel && ups[Upgrade::Irradiate as usize] > 0 && u.energy >= 75 * FP => {
                    if self.unit(target).map(|t| unit_def(t.kind).bio).unwrap_or(false) {
                        if let Some(t) = self.unit_mut(target) { t.irradiate = 600; }
                        if let Some(s) = self.unit_mut(id) { s.energy -= 75 * FP; }
                    }
                }
                "emp" if u.kind == Kind::ScienceVessel && ups[Upgrade::Emp as usize] > 0 && u.energy >= 100 * FP => {
                    let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && dist(v.x, v.y, x * FP, y * FP) < 64 * FP).map(|v| v.id).collect();
                    for vid in victims {
                        if let Some(v) = self.unit_mut(vid) { v.shield = 0; v.energy = 0; }
                    }
                    if let Some(s) = self.unit_mut(id) { s.energy -= 100 * FP; }
                }
                "yamato" if u.kind == Kind::Battlecruiser && ups[Upgrade::Yamato as usize] > 0 && u.energy >= 150 * FP => {
                    self.apply_damage(target, 260, Dmg::Explosive, false);
                    if let Some(b) = self.unit_mut(id) { b.energy -= 150 * FP; }
                }
                "storm" if u.kind == Kind::HighTemplar && ups[Upgrade::PsionicStorm as usize] > 0 && u.energy >= 75 * FP => {
                    self.fields.push(Field { x: x * FP, y: y * FP, radius: 48, left: 50, kind: 0, owner: player });
                    if let Some(h) = self.unit_mut(id) { h.energy -= 75 * FP; }
                }
                "hallucination" if u.kind == Kind::HighTemplar && ups[Upgrade::Hallucination as usize] > 0 && u.energy >= 100 * FP => {
                    if let Some(t) = self.unit(target).cloned() {
                        if t.owner == player {
                            for k in 0..2 {
                                let hid = self.spawn(player, t.kind, t.x + (k * 16) * FP, t.y);
                                if let Some(h) = self.unit_mut(hid) { h.halluc = true; h.hp = unit_def(t.kind).hp * FP; }
                            }
                            if let Some(h) = self.unit_mut(id) { h.energy -= 100 * FP; }
                        }
                    }
                }
                "feedback" if u.kind == Kind::DarkArchon && u.energy >= 50 * FP => {
                    if let Some(t) = self.unit(target).cloned() {
                        let dmg = (t.energy / FP) as i16;
                        self.apply_damage(target, dmg, Dmg::Spell, false);
                        if let Some(t) = self.unit_mut(target) { t.energy = 0; }
                        if let Some(d) = self.unit_mut(id) { d.energy -= 50 * FP; }
                    }
                }
                "maelstrom" if u.kind == Kind::DarkArchon && ups[Upgrade::Maelstrom as usize] > 0 && u.energy >= 100 * FP => {
                    let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && unit_def(v.kind).bio && dist(v.x, v.y, x * FP, y * FP) < 48 * FP).map(|v| v.id).collect();
                    for vid in victims { if let Some(v) = self.unit_mut(vid) { v.storm = 170; } }
                    if let Some(d) = self.unit_mut(id) { d.energy -= 100 * FP; }
                }
                "mindcontrol" if u.kind == Kind::DarkArchon && ups[Upgrade::MindControl as usize] > 0 && u.energy >= 150 * FP => {
                    if let Some(t) = self.unit(target) {
                        if t.owner != player && t.owner != 255 && !unit_def(t.kind).building {
                            if let Some(t) = self.unit_mut(target) { t.owner = player; t.order = Order::Idle; }
                            if let Some(d) = self.unit_mut(id) { d.energy -= 150 * FP; d.shield = 0; }
                        }
                    }
                }
                "stasis" if u.kind == Kind::Arbiter && ups[Upgrade::Stasis as usize] > 0 && u.energy >= 100 * FP => {
                    let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && v.owner != 255 && dist(v.x, v.y, x * FP, y * FP) < 48 * FP).map(|v| v.id).collect();
                    for vid in victims { if let Some(v) = self.unit_mut(vid) { v.stasis = 1000; } }
                    if let Some(a) = self.unit_mut(id) { a.energy -= 100 * FP; }
                }
                "recall" if u.kind == Kind::Arbiter && ups[Upgrade::Recall as usize] > 0 && u.energy >= 150 * FP => {
                    let (ax, ay) = (u.x, u.y);
                    let ids: Vec<u16> = self.units.iter().filter(|v| v.alive && v.owner == player && !unit_def(v.kind).building && dist(v.x, v.y, x * FP, y * FP) < 80 * FP).map(|v| v.id).collect();
                    for vid in ids { if let Some(v) = self.unit_mut(vid) { v.x = ax; v.y = ay; } }
                    if let Some(a) = self.unit_mut(id) { a.energy -= 150 * FP; }
                }
                "disruption" if u.kind == Kind::Corsair && ups[Upgrade::DisruptionWeb as usize] > 0 && u.energy >= 125 * FP => {
                    self.fields.push(Field { x: x * FP, y: y * FP, radius: 60, left: 360, kind: 2, owner: player });
                    if let Some(c) = self.unit_mut(id) { c.energy -= 125 * FP; }
                }
                "ensnare" if u.kind == Kind::Queen && ups[Upgrade::Ensnare as usize] > 0 && u.energy >= 75 * FP => {
                    let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && v.owner != player && dist(v.x, v.y, x * FP, y * FP) < 96 * FP).map(|v| v.id).collect();
                    for vid in victims { if let Some(v) = self.unit_mut(vid) { v.ensnare = 952; } }
                    if let Some(q) = self.unit_mut(id) { q.energy -= 75 * FP; }
                }
                "broodling" if u.kind == Kind::Queen && ups[Upgrade::Broodling as usize] > 0 && u.energy >= 150 * FP => {
                    if let Some(t) = self.unit(target).cloned() {
                        if !unit_def(t.kind).mech && !unit_def(t.kind).flyer && !unit_def(t.kind).building {
                            let (tx, ty) = (t.x, t.y);
                            self.kill(target, true);
                            self.spawn(player, Kind::Broodling, tx, ty);
                            self.spawn(player, Kind::Broodling, tx + 10 * FP, ty);
                            if let Some(q) = self.unit_mut(id) { q.energy -= 150 * FP; }
                        }
                    }
                }
                "plague" if u.kind == Kind::Defiler && ups[Upgrade::Plague as usize] > 0 && u.energy >= 150 * FP => {
                    let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && v.owner != 255 && dist(v.x, v.y, x * FP, y * FP) < 64 * FP).map(|v| v.id).collect();
                    for vid in victims { if let Some(v) = self.unit_mut(vid) { v.plague = 600; } }
                    if let Some(d) = self.unit_mut(id) { d.energy -= 150 * FP; }
                }
                "swarm" if u.kind == Kind::Defiler && u.energy >= 100 * FP => {
                    self.fields.push(Field { x: x * FP, y: y * FP, radius: 96, left: 600, kind: 1, owner: player });
                    if let Some(d) = self.unit_mut(id) { d.energy -= 100 * FP; }
                }
                "consume" if u.kind == Kind::Defiler && ups[Upgrade::Consume as usize] > 0 => {
                    if let Some(t) = self.unit(target).cloned() {
                        if t.owner == player && unit_def(t.kind).bio && t.id != id {
                            self.kill(target, false);
                            if let Some(d) = self.unit_mut(id) { d.energy = (d.energy + 50 * FP).min(200 * FP); }
                        }
                    }
                }
                "scan" if u.kind == Kind::Comsat && u.energy >= 50 * FP => {
                    // Reveal is handled by marking fog visible around the point for this frame and the next few. We stamp fog directly.
                    self.reveal(player, x, y, 10);
                    if let Some(c) = self.unit_mut(id) { c.energy -= 50 * FP; }
                }
                "heal" if u.kind == Kind::Medic => {}
                "merge" if matches!(u.kind, Kind::HighTemplar | Kind::DarkTemplar) => {
                    let want = if u.kind == Kind::HighTemplar { Kind::HighTemplar } else { Kind::DarkTemplar };
                    let other = ids.iter().copied().find(|oid| *oid != id && self.unit(*oid).map(|o| o.kind == want && o.owner == player && o.alive).unwrap_or(false));
                    if let Some(oid) = other {
                        let (x, y) = (u.x, u.y);
                        self.kill(id, false);
                        self.kill(oid, false);
                        let kind = if want == Kind::HighTemplar { Kind::Archon } else { Kind::DarkArchon };
                        self.spawn(player, kind, x, y);
                    }
                }
                "nuke" if u.kind == Kind::Ghost => {
                    let silo = self.units.iter().any(|b| b.alive && b.owner == player && b.kind == Kind::NuclearSilo && b.complete && b.carry > 0);
                    if silo {
                        let victims: Vec<u16> = self.units.iter().filter(|v| v.alive && v.owner != 255 && dist(v.pixel_x(), v.pixel_y(), x, y) < 8 * 32).map(|v| v.id).collect();
                        for vid in victims {
                            let dd = self.unit(vid).map(|v| dist(v.pixel_x(), v.pixel_y(), x, y)).unwrap_or(999);
                            let dmg = if dd < 64 { 500 } else if dd < 128 { 333 } else { 166 };
                            self.apply_damage(vid, dmg, Dmg::Explosive, true);
                        }
                        if let Some(s) = self.units.iter().find(|b| b.alive && b.owner == player && b.kind == Kind::NuclearSilo && b.carry > 0) {
                            let sid = s.id;
                            if let Some(s) = self.unit_mut(sid) { s.carry = 0; }
                        }
                    }
                }
                "armsilo" if u.kind == Kind::NuclearSilo && u.carry == 0 => {
                    let p = &mut self.players[player as usize];
                    if p.minerals >= 200 && p.gas >= 200 {
                        p.minerals -= 200; p.gas -= 200;
                        if let Some(s) = self.unit_mut(id) { s.carry = 1; }
                    }
                }
                _ => {}
            }
        }
    }

    fn load(&mut self, player: u8, transport: u16, ids: &[u16]) {
        let Some(tr) = self.unit(transport).cloned() else { return };
        if tr.owner != player { return; }
        let bunker = tr.kind == Kind::Bunker;
        let ship = matches!(tr.kind, Kind::Dropship | Kind::Shuttle | Kind::Overlord);
        if ship && tr.kind == Kind::Overlord && self.players[player as usize].upgrades[Upgrade::VentralSacs as usize] == 0 { return; }
        if !bunker && !ship { return; }
        let mut used: i32 = tr.loaded.iter().map(|id| self.unit(*id).map(|u| cargo_slots(u.kind)).unwrap_or(0)).sum();
        let cap = if bunker { 4 } else { 8 };
        for &id in ids {
            let Some(u) = self.unit(id).cloned() else { continue };
            if u.owner != player || unit_def(u.kind).building || unit_def(u.kind).flyer { continue; }
            if bunker && !matches!(u.kind, Kind::Marine | Kind::Firebat | Kind::Ghost | Kind::Medic) { continue; }
            let slots = if bunker { 1 } else { cargo_slots(u.kind) };
            if used + slots > cap { break; }
            if dist(u.x, u.y, tr.x, tr.y) > 64 * FP { continue; }
            used += slots;
            if let Some(u) = self.unit_mut(id) { u.inside = transport; }
            if let Some(t) = self.unit_mut(transport) { t.loaded.push(id); }
        }
    }

    fn unload(&mut self, player: u8, transport: u16) {
        let Some(tr) = self.unit(transport).cloned() else { return };
        if tr.owner != player { return; }
        for id in tr.loaded {
            if let Some(u) = self.unit_mut(id) {
                u.inside = 0;
                u.x = tr.x;
                u.y = tr.y + 24 * FP;
            }
        }
        if let Some(t) = self.unit_mut(transport) { t.loaded.clear(); }
    }

    fn recompute_fog(&mut self) {
        let tw = self.map.tiles_w;
        let th = self.map.tiles_h;
        for p in 0..self.players.len() {
            for v in self.fog[p].iter_mut() {
                if *v == 2 { *v = 1; }
            }
        }
        let seers: Vec<(u8, i32, i32, i32, bool)> = self.units.iter().filter(|u| u.alive && u.inside == 0 && u.owner != 255).map(|u| {
            let mut sight = unit_def(u.kind).sight as i32;
            if u.flare { sight = 1; }
            (u.owner, u.pixel_x() / TILE, u.pixel_y() / TILE, sight, unit_def(u.kind).detector && !u.flare)
        }).collect();
        for (owner, x, y, sight, _) in seers {
            if owner as usize >= self.players.len() { continue; }
            for oy in -sight..=sight {
                for ox in -sight..=sight {
                    if ox * ox + oy * oy > sight * sight { continue; }
                    let tx = x + ox;
                    let ty = y + oy;
                    if !self.map.in_bounds(tx, ty) { continue; }
                    // High ground vision: low ground does not reveal higher tiles unless already seen this pass from a unit on that height. Simplified: a unit reveals a higher tile only if the seer is on equal or higher ground.
                    let seer_h = self.map.tile(x, y).height;
                    let tile_h = self.map.tile(tx, ty).height;
                    if tile_h > seer_h { continue; }
                    let i = (ty * tw + tx) as usize;
                    self.fog[owner as usize][i] = 2;
                    // allies
                    let team = self.players[owner as usize].team;
                    for q in 0..self.players.len() {
                        if self.players[q].team == team { self.fog[q][i] = 2; }
                    }
                }
            }
        }
        let _ = th;
    }

    fn reveal(&mut self, player: u8, x: i32, y: i32, radius: i32) {
        let tx = x / TILE;
        let ty = y / TILE;
        for oy in -radius..=radius {
            for ox in -radius..=radius {
                if ox * ox + oy * oy > radius * radius { continue; }
                let x = tx + ox;
                let y = ty + oy;
                if self.map.in_bounds(x, y) {
                    let i = (y * self.map.tiles_w + x) as usize;
                    if (player as usize) < self.fog.len() { self.fog[player as usize][i] = 2; }
                }
            }
        }
    }

    fn check_end(&mut self) {
        for p in 0..self.players.len() {
            if self.players[p].defeated { continue; }
            let buildings = self.units.iter().any(|u| u.alive && u.owner == p as u8 && unit_def(u.kind).building);
            if !buildings {
                self.players[p].defeated = true;
                self.note(p as u8, 6, 0, 0, "Defeated");
            }
        }
        let mut teams: Vec<u8> = self.players.iter().filter(|p| !p.defeated).map(|p| p.team).collect();
        teams.sort();
        teams.dedup();
        if teams.len() <= 1 && self.players.len() > 1 {
            self.over = true;
            self.winner = self.players.iter().position(|p| !p.defeated).map(|i| i as u8);
        }
    }

    fn separate(&mut self) {
        let cell = 24;
        let w = self.map.pixel_w() / cell + 2;
        let h = self.map.pixel_h() / cell + 2;
        let mut bins = vec![Vec::<usize>::new(); (w * h) as usize];
        for (i, u) in self.units.iter().enumerate() {
            if !u.alive || u.inside != 0 { continue; }
            if unit_def(u.kind).building || unit_def(u.kind).flyer || u.lifted { continue; }
            let x = (u.pixel_x() / cell).clamp(0, w - 1);
            let y = (u.pixel_y() / cell).clamp(0, h - 1);
            bins[(y * w + x) as usize].push(i);
        }
        let min = 10 * FP;
        for y in 0..h {
            for x in 0..w {
                let mut near = Vec::new();
                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let nx = x + ox;
                        let ny = y + oy;
                        if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                        near.extend_from_slice(&bins[(ny * w + nx) as usize]);
                    }
                }
                for &i in &bins[(y * w + x) as usize] {
                    for &j in &near {
                        if j <= i { continue; }
                        let dx = self.units[j].x - self.units[i].x;
                        let dy = self.units[j].y - self.units[i].y;
                        let d2 = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64);
                        if d2 > 0 && d2 < (min as i64) * (min as i64) {
                            let d = isqrt(d2).max(1) as i32;
                            let push = (min - d) / 4;
                            let px = dx * push / d;
                            let py = dy * push / d;
                            self.units[i].x -= px;
                            self.units[i].y -= py;
                            self.units[j].x += px;
                            self.units[j].y += py;
                        }
                    }
                }
            }
        }
    }

    fn steer(&mut self, id: u16, tx: i32, ty: i32) {
        let Some(u) = self.unit(id).cloned() else { return };
        if unit_def(u.kind).flyer || u.lifted {
            self.steer_air(id, tx, ty);
            return;
        }
        let need_path = u.path.is_empty();
        if need_path && self.path_budget > 0 {
            self.path_budget -= 1;
            let path = self.find_path(u.pixel_x(), u.pixel_y(), tx / FP, ty / FP);
            if let Some(unit) = self.unit_mut(id) { unit.path = path; }
        }
        let next = self.unit(id).and_then(|u| u.path.first().copied()).unwrap_or((tx / FP, ty / FP));
        self.step_move(id, next.0 * FP, next.1 * FP);
        if self.arrived(id, next.0 * FP, next.1 * FP, 6) {
            if let Some(unit) = self.unit_mut(id) {
                if !unit.path.is_empty() { unit.path.remove(0); }
            }
        }
    }

    fn steer_air(&mut self, id: u16, tx: i32, ty: i32) {
        self.step_move(id, tx, ty);
    }

    fn step_move(&mut self, id: u16, tx: i32, ty: i32) {
        let Some(u) = self.unit(id).cloned() else { return };
        let sp = self.speed_of(&u);
        let dx = tx - u.x;
        let dy = ty - u.y;
        let d = isqrt((dx as i64) * (dx as i64) + (dy as i64) * (dy as i64)) as i32;
        if d <= sp || d == 0 {
            if let Some(u) = self.unit_mut(id) { u.x = tx; u.y = ty; }
        } else if let Some(u) = self.unit_mut(id) {
            u.x += dx * sp / d;
            u.y += dy * sp / d;
            u.facing = facing_of(dx, dy);
        }
        // Keep inside the map.
        let max_x = (self.map.pixel_w() - 1) * FP;
        let max_y = (self.map.pixel_h() - 1) * FP;
        if let Some(u) = self.unit_mut(id) {
            u.x = u.x.clamp(0, max_x);
            u.y = u.y.clamp(0, max_y);
        }
    }

    fn find_path(&self, sx: i32, sy: i32, gx: i32, gy: i32) -> Vec<(i32, i32)> {
        let sw = self.walk_w;
        let sh = self.walk_h;
        let mut sx = (sx / 8).clamp(0, sw - 1);
        let mut sy = (sy / 8).clamp(0, sh - 1);
        let mut gx = (gx / 8).clamp(0, sw - 1);
        let mut gy = (gy / 8).clamp(0, sh - 1);
        if self.walk[(sy * sw + sx) as usize] == 0 { 
            if let Some((x, y)) = self.nearest_walk(sx, sy) { sx = x; sy = y; }
        }
        if self.walk[(gy * sw + gx) as usize] == 0 {
            if let Some((x, y)) = self.nearest_walk(gx, gy) { gx = x; gy = y; }
        }
        let start = (sy * sw + sx) as usize;
        let goal = (gy * sw + gx) as usize;
        if start == goal { return vec![(gx * 8 + 4, gy * 8 + 4)]; }
        let n = (sw * sh) as usize;
        let mut came = vec![u32::MAX; n];
        let mut gscore = vec![i32::MAX; n];
        let mut open = std::collections::BinaryHeap::new();
        gscore[start] = 0;
        open.push(std::cmp::Reverse((heuristic(sx, sy, gx, gy), start as u32)));
        let mut found = false;
        let mut expands = 0;
        while let Some(std::cmp::Reverse((_, cur))) = open.pop() {
            let cur = cur as usize;
            if cur == goal { found = true; break; }
            expands += 1;
            if expands > 1800 { break; }
            let cx = (cur as i32) % sw;
            let cy = (cur as i32) / sw;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= sw || ny >= sh { continue; }
                let ni = (ny * sw + nx) as usize;
                if self.walk[ni] == 0 { continue; }
                let step = if dx != 0 && dy != 0 { 14 } else { 10 };
                let ng = gscore[cur].saturating_add(step);
                if ng < gscore[ni] {
                    gscore[ni] = ng;
                    came[ni] = cur as u32;
                    let f = ng + heuristic(nx, ny, gx, gy);
                    open.push(std::cmp::Reverse((f, ni as u32)));
                }
            }
        }
        if !found { return vec![(gx * 8 + 4, gy * 8 + 4)]; }
        let mut cells = Vec::new();
        let mut cur = goal;
        while cur != start {
            let x = (cur as i32) % sw;
            let y = (cur as i32) / sw;
            cells.push((x * 8 + 4, y * 8 + 4));
            let prev = came[cur];
            if prev == u32::MAX { break; }
            cur = prev as usize;
        }
        cells.reverse();
        // Thin the path.
        let mut thin = Vec::new();
        for (i, c) in cells.iter().enumerate() {
            if i % 3 == 0 || i + 1 == cells.len() { thin.push(*c); }
        }
        thin
    }

    fn nearest_walk(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        for r in 1..12 {
            for oy in -r..=r {
                for ox in -r..=r {
                    let nx = x + ox;
                    let ny = y + oy;
                    if nx >= 0 && ny >= 0 && nx < self.walk_w && ny < self.walk_h && self.walk[(ny * self.walk_w + nx) as usize] == 1 {
                        return Some((nx, ny));
                    }
                }
            }
        }
        None
    }

    fn rebuild_bins(&mut self) {
        let cell = 96;
        let w = self.map.pixel_w() / cell + 2;
        let h = self.map.pixel_h() / cell + 2;
        self.bin_w = w;
        self.bins.clear();
        self.bins.resize(w as usize * h as usize, Vec::new());
        for u in &self.units {
            if !u.alive || u.inside != 0 { continue; }
            let x = (u.pixel_x() / cell).clamp(0, w - 1);
            let y = (u.pixel_y() / cell).clamp(0, h - 1);
            self.bins[(y * w + x) as usize].push(u.id);
        }
    }

    fn rebuild_walk(&mut self) {
        for y in 0..self.walk_h {
            for x in 0..self.walk_w {
                let tx = x / 4;
                let ty = y / 4;
                let t = self.map.tile(tx, ty);
                self.walk[(y * self.walk_w + x) as usize] = if t.walk { 1 } else { 0 };
            }
        }
    }

    fn stamp_building(&mut self, kind: Kind, tx: i32, ty: i32, block: bool) {
        let d = unit_def(kind);
        for y in ty..ty + d.th as i32 {
            for x in tx..tx + d.tw as i32 {
                for wy in 0..4 {
                    for wx in 0..4 {
                        let cx = x * 4 + wx;
                        let cy = y * 4 + wy;
                        if cx >= 0 && cy >= 0 && cx < self.walk_w && cy < self.walk_h {
                            self.walk[(cy * self.walk_w + cx) as usize] = if block { 0 } else if self.map.tile(x, y).walk { 1 } else { 0 };
                        }
                    }
                }
            }
        }
    }

    pub fn can_place(&self, kind: Kind, tx: i32, ty: i32, player: u8) -> bool {
        let d = unit_def(kind);
        if matches!(kind, Kind::Refinery | Kind::Assimilator | Kind::Extractor) {
            return self.units.iter().any(|g| g.alive && g.kind == Kind::Geyser && g.inside == 0 && (g.pixel_x() / TILE - tx).abs() <= 2 && (g.pixel_y() / TILE - ty).abs() <= 2);
        }
        for y in ty..ty + d.th as i32 {
            for x in tx..tx + d.tw as i32 {
                let t = self.map.tile(x, y);
                if !t.build { return false; }
                if self.players[player as usize].race == Race::Zerg && !matches!(kind, Kind::Hatchery | Kind::Extractor) {
                    let i = self.map.idx(x, y);
                    if self.creep.get(i).copied().unwrap_or(0) == 0 { return false; }
                }
            }
        }
        if self.players[player as usize].race == Race::Protoss && !matches!(kind, Kind::Nexus | Kind::Pylon | Kind::Assimilator) {
            let cx = tx * TILE + d.tw as i32 * 16;
            let cy = ty * TILE + d.th as i32 * 16;
            let powered = self.units.iter().any(|u| u.alive && u.complete && u.owner == player && u.kind == Kind::Pylon && dist(u.pixel_x(), u.pixel_y(), cx, cy) < 8 * 32);
            if !powered { return false; }
        }
        // Overlap with buildings
        for u in &self.units {
            if !u.alive || !unit_def(u.kind).building || u.lifted { continue; }
            let ud = unit_def(u.kind);
            let ux = u.pixel_x() / TILE - ud.tw as i32 / 2;
            let uy = u.pixel_y() / TILE - ud.th as i32 / 2;
            if tx < ux + ud.tw as i32 && tx + d.tw as i32 > ux && ty < uy + ud.th as i32 && ty + d.th as i32 > uy {
                return false;
            }
        }
        true
    }

    fn spread_creep(&mut self, cx: i32, cy: i32, r: i32) {
        for y in (cy - r)..=(cy + r) {
            for x in (cx - r)..=(cx + r) {
                if (x - cx) * (x - cx) + (y - cy) * (y - cy) > r * r { continue; }
                if self.map.in_bounds(x, y) {
                    let i = self.map.idx(x, y);
                    if i < self.creep.len() { self.creep[i] = 1; }
                }
            }
        }
    }

    fn powered(&self, id: u16) -> bool {
        let Some(u) = self.unit(id) else { return false };
        if unit_def(u.kind).race != Race::Protoss { return true; }
        if matches!(u.kind, Kind::Nexus | Kind::Pylon | Kind::Assimilator) { return true; }
        self.units.iter().any(|p| p.alive && p.complete && p.owner == u.owner && p.kind == Kind::Pylon && dist(p.x, p.y, u.x, u.y) < 8 * 32 * FP)
    }

    fn tech_ok(&self, player: u8, kind: Kind) -> bool {
        for need in prereqs(kind) {
            if !self.has_complete(player, *need) {
                // Lair/Hive count as hatchery for larva production only; prereqs are explicit.
                if *need == Kind::Lair && self.has_complete(player, Kind::Hive) { continue; }
                if *need == Kind::Spire && self.has_complete(player, Kind::GreaterSpire) { continue; }
                return false;
            }
        }
        true
    }

    fn has_complete(&self, player: u8, kind: Kind) -> bool {
        self.units.iter().any(|u| u.alive && u.complete && u.owner == player && (u.kind == kind || (kind == Kind::Hatchery && matches!(u.kind, Kind::Lair | Kind::Hive)) || (kind == Kind::Lair && u.kind == Kind::Hive)))
    }

    pub fn supply(&self, player: u8) -> (i32, i32) {
        let mut used = 0;
        let mut cap = 0;
        for u in &self.units {
            if !u.alive || u.owner != player { continue; }
            let d = unit_def(u.kind);
            if u.complete || !d.building {
                used += d.supply as i32;
                if u.complete { cap += d.supply_provided as i32; }
            }
            if u.kind == Kind::Egg {
                if let Some(k) = u.morph_to { used += unit_def(k).supply as i32 * if k == Kind::Zergling || k == Kind::Scourge { 2 } else { 1 }; }
            }
        }
        // Supply is stored in half units. Display divides by 2.
        (used, cap.min(400))
    }

    fn speed_of(&self, u: &Unit) -> i32 {
        let mut sp = unit_def(u.kind).speed;
        let ups = &self.players[u.owner as usize].upgrades;
        if u.stim > 0 { sp = sp * 3 / 2; }
        if u.ensnare > 0 { sp /= 2; }
        if u.kind == Kind::Zealot && ups[Upgrade::LegEnhancements as usize] > 0 { sp = sp * 3 / 2; }
        if u.kind == Kind::Zergling && ups[Upgrade::MetabolicBoost as usize] > 0 { sp = sp * 3 / 2; }
        if u.kind == Kind::Hydralisk && ups[Upgrade::MuscularAugments as usize] > 0 { sp = sp * 3 / 2; }
        if u.kind == Kind::Ultralisk && ups[Upgrade::Anabolic as usize] > 0 { sp = sp * 3 / 2; }
        if u.kind == Kind::Vulture && ups[Upgrade::IonThrusters as usize] > 0 { sp = sp * 3 / 2; }
        if u.kind == Kind::Overlord && ups[Upgrade::Pneumatized as usize] > 0 { sp = spd_px(3.33); }
        if u.lifted { sp = spd_px(1.67); }
        sp
    }

    fn cooldown_of(&self, id: u16, base: u16) -> u16 {
        let Some(u) = self.unit(id) else { return base };
        let mut cd = base;
        if u.stim > 0 { cd = cd / 2; }
        if u.ensnare > 0 { cd = cd.saturating_mul(2); }
        if u.kind == Kind::Zergling && self.players[u.owner as usize].upgrades[Upgrade::AdrenalGlands as usize] > 0 {
            cd = 6;
        }
        cd.max(1)
    }

    fn range_of(&self, u: &Unit, w: &Weapon) -> i32 {
        let mut r = w.range as i32;
        let ups = &self.players[u.owner as usize].upgrades;
        if u.kind == Kind::Marine && ups[Upgrade::U238 as usize] > 0 { r += 32; }
        if u.kind == Kind::Dragoon && ups[Upgrade::Singularity as usize] > 0 { r += 64; }
        if u.kind == Kind::Hydralisk && ups[Upgrade::GroovedSpines as usize] > 0 { r += 32; }
        if u.kind == Kind::Goliath && w.air && !w.ground && ups[Upgrade::Charon as usize] > 0 { r += 96; }
        if u.inside != 0 {
            if self.unit(u.inside).map(|t| t.kind == Kind::Bunker).unwrap_or(false) { r += 32; }
        }
        r
    }

    fn weapon_for(&self, a: &Unit, t: &Unit) -> Option<Weapon> {
        let d = unit_def(a.kind);
        let flyer = unit_def(t.kind).flyer || t.lifted;
        let w = if flyer { d.air } else { d.ground };
        if w.damage <= 0 { None } else { Some(w) }
    }

    fn attack_level(&self, owner: u8, kind: Kind, air_weapon: bool) -> u8 {
        if owner as usize >= self.players.len() { return 0; }
        let u = &self.players[owner as usize].upgrades;
        match kind {
            Kind::Marine | Kind::Firebat | Kind::Ghost => u[Upgrade::InfantryWeapons as usize],
            Kind::Vulture | Kind::SiegeTank | Kind::SiegeTankSieged | Kind::Goliath => u[Upgrade::VehicleWeapons as usize],
            Kind::Wraith | Kind::Battlecruiser | Kind::Valkyrie => u[Upgrade::ShipWeapons as usize],
            Kind::Zealot | Kind::Dragoon | Kind::DarkTemplar | Kind::Archon => u[Upgrade::GroundWeapons as usize],
            Kind::Scout | Kind::Carrier | Kind::Arbiter | Kind::Corsair | Kind::Interceptor => u[Upgrade::AirWeapons as usize],
            Kind::Zergling | Kind::Ultralisk | Kind::Broodling => u[Upgrade::MeleeAttacks as usize],
            Kind::Hydralisk | Kind::Lurker => u[Upgrade::MissileAttacks as usize],
            Kind::Mutalisk | Kind::Guardian | Kind::Devourer => u[Upgrade::FlyerAttacks as usize],
            _ => { let _ = air_weapon; 0 }
        }
    }

    fn armor_level(&self, owner: u8, kind: Kind) -> u8 {
        if owner as usize >= self.players.len() { return 0; }
        let u = &self.players[owner as usize].upgrades;
        let d = unit_def(kind);
        if d.building {
            return 0;
        }
        match d.race {
            Race::Terran if d.flyer => u[Upgrade::ShipPlating as usize],
            Race::Terran if d.mech => u[Upgrade::VehiclePlating as usize],
            Race::Terran => u[Upgrade::InfantryArmor as usize],
            Race::Protoss if d.flyer => u[Upgrade::AirArmor as usize],
            Race::Protoss => u[Upgrade::GroundArmor as usize],
            Race::Zerg if d.flyer => u[Upgrade::FlyerCarapace as usize],
            Race::Zerg => u[Upgrade::Carapace as usize],
        }
    }

    fn allied(&self, a: u8, b: u8) -> bool {
        if a == b { return true; }
        match (self.players.get(a as usize), self.players.get(b as usize)) {
            (Some(pa), Some(pb)) => pa.team == pb.team,
            _ => false,
        }
    }

    fn visible_to(&self, player: u8, x: i32, y: i32) -> bool {
        let tx = x / TILE;
        let ty = y / TILE;
        if !self.map.in_bounds(tx, ty) { return false; }
        self.fog.get(player as usize).and_then(|f| f.get(self.map.idx(tx, ty))).copied().unwrap_or(0) == 2
    }

    fn detected_by(&self, player: u8, u: &Unit) -> bool {
        self.units.iter().any(|d| d.alive && d.owner < self.players.len() as u8 && self.allied(player, d.owner) && unit_def(d.kind).detector && !d.flare && dist(d.x, d.y, u.x, u.y) < (unit_def(d.kind).sight as i32) * TILE * FP)
    }

    fn nearest_mineral(&self, id: u16) -> Option<u16> {
        let u = self.unit(id)?;
        self.units.iter().filter(|m| m.alive && m.kind == Kind::Mineral && m.carry > 0).min_by_key(|m| dist2(m.x, m.y, u.x, u.y)).map(|m| m.id)
    }

    fn arrived(&self, id: u16, x: i32, y: i32, px: i32) -> bool {
        self.unit(id).map(|u| dist(u.x, u.y, x, y) <= px * FP).unwrap_or(false)
    }

    fn owns(&self, player: u8, id: u16) -> bool {
        self.unit(id).map(|u| u.alive && u.owner == player).unwrap_or(false)
    }
    fn owns_mobile(&self, player: u8, id: u16) -> bool {
        self.unit(id).map(|u| u.alive && u.owner == player && (!unit_def(u.kind).building || u.lifted) && u.kind != Kind::Larva).unwrap_or(false)
    }

    pub fn unit(&self, id: u16) -> Option<&Unit> {
        let i = id as usize;
        if i < self.units.len() && self.units[i].id == id {
            Some(&self.units[i])
        } else {
            self.units.iter().find(|u| u.id == id)
        }
    }
    fn unit_mut(&mut self, id: u16) -> Option<&mut Unit> {
        let i = id as usize;
        if i < self.units.len() && self.units[i].id == id {
            Some(&mut self.units[i])
        } else {
            self.units.iter_mut().find(|u| u.id == id)
        }
    }

    fn spawn(&mut self, owner: u8, kind: Kind, x: i32, y: i32) -> u16 {
        if self.units.is_empty() {
            self.units.push(Self::blank_unit());
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let d = unit_def(kind);
        let energy = if d.caster { 50 * FP } else { 0 };
        let unit = Unit {
            id, owner, kind, x, y,
            hp: d.hp * FP,
            shield: d.shield * FP,
            energy,
            cooldown: 0,
            order: Order::Idle,
            path: Vec::new(),
            target: 0,
            timer: 0,
            carry: 0,
            carry_gas: false,
            queue: Vec::new(),
            progress: 0,
            research: None,
            research_left: 0,
            larva: 0,
            larva_timer: 0,
            loaded: Vec::new(),
            inside: 0,
            stim: 0,
            lockdown: 0,
            stasis: 0,
            storm: 0,
            plague: 0,
            irradiate: 0,
            ensnare: 0,
            flare: false,
            cloaked: matches!(kind, Kind::DarkTemplar | Kind::Observer),
            burrowed: false,
            lifted: false,
            complete: true,
            rally: None,
            scarabs: if kind == Kind::Reaver { 5 } else { 0 },
            mines: if kind == Kind::Vulture { 0 } else { 0 },
            morph_to: None,
            alive: true,
            halluc: false,
            facing: 0,
        };
        if self.units.len() == id as usize {
            self.units.push(unit);
        } else if (id as usize) < self.units.len() {
            self.units[id as usize] = unit;
        } else {
            while self.units.len() < id as usize { self.units.push(Self::blank_unit()); }
            self.units.push(unit);
        }
        id
    }

    fn blank_unit() -> Unit {
        Unit {
            id: 0, owner: 255, kind: Kind::Larva, x: 0, y: 0, hp: 0, shield: 0, energy: 0,
            cooldown: 0, order: Order::Idle, path: Vec::new(), target: 0, timer: 0, carry: 0,
            carry_gas: false, queue: Vec::new(), progress: 0, research: None, research_left: 0,
            larva: 0, larva_timer: 0, loaded: Vec::new(), inside: 0, stim: 0, lockdown: 0,
            stasis: 0, storm: 0, plague: 0, irradiate: 0, ensnare: 0, flare: false, cloaked: false,
            burrowed: false, lifted: false, complete: false, rally: None, scarabs: 0, mines: 0,
            morph_to: None, alive: false, halluc: false, facing: 0,
        }
    }

    fn kill(&mut self, id: u16, _refund_queue: bool) {
        let Some(u) = self.unit(id).cloned() else { return };
        if unit_def(u.kind).building && u.owner != 255 {
            let d = unit_def(u.kind);
            let tx = u.pixel_x() / TILE - d.tw as i32 / 2;
            let ty = u.pixel_y() / TILE - d.th as i32 / 2;
            if !u.lifted { self.stamp_building(u.kind, tx, ty, false); }
            for q in &u.queue {
                let qd = unit_def(*q);
                if (u.owner as usize) < self.players.len() {
                    self.players[u.owner as usize].minerals += qd.minerals as i32;
                    self.players[u.owner as usize].gas += qd.gas as i32;
                }
            }
        }
        if let Some(u) = self.unit_mut(id) {
            u.alive = false;
            u.hp = 0;
        }
    }

    fn note(&mut self, player: u8, kind: u8, x: i32, y: i32, text: &str) {
        if self.events.len() > 32 { return; }
        self.events.push(Event { player, kind, x, y, text: text.to_string() });
    }

    /// Used by the stress harness to place a finished army without waiting on the economy.
    pub fn debug_spawn(&mut self, owner: u8, kind: Kind, x_px: i32, y_px: i32) -> u16 {
        self.spawn(owner, kind, x_px * FP, y_px * FP)
    }

    pub fn checksum(&self) -> u64 {
        let mut h = self.frame as u64 ^ self.seed;
        for u in &self.units {
            if !u.alive { continue; }
            h = h.wrapping_mul(16777619) ^ u.id as u64;
            h = h.wrapping_add(u.x as u64).wrapping_add((u.y as u64) << 1).wrapping_add(u.hp as u64);
        }
        for p in &self.players {
            h = h.wrapping_add(p.minerals as u64).wrapping_add(p.gas as u64);
        }
        h
    }

    pub fn creep_at(&self, tx: i32, ty: i32) -> bool {
        if !self.map.in_bounds(tx, ty) { return false; }
        self.creep.get(self.map.idx(tx, ty)).copied().unwrap_or(0) != 0
    }
}

fn race_is_random_placeholder(_race: Race) -> bool {
    false
}

fn self_energy_cap(_kind: Kind, _up: bool) -> i32 { 200 * FP }

fn cargo_slots(kind: Kind) -> i32 {
    match unit_def(kind).size {
        Size::Small => 1,
        Size::Medium => 2,
        Size::Large => 4,
    }
}

fn spd_px(px: f32) -> i32 { (px * 256.0) as i32 }

fn dist(ax: i32, ay: i32, bx: i32, by: i32) -> i32 {
    let dx = (ax - bx) as i64;
    let dy = (ay - by) as i64;
    isqrt(dx * dx + dy * dy) as i32
}
fn dist2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let dx = (ax - bx) as i64;
    let dy = (ay - by) as i64;
    dx * dx + dy * dy
}
fn isqrt(n: i64) -> i64 {
    if n <= 0 { return 0; }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}
fn heuristic(x: i32, y: i32, gx: i32, gy: i32) -> i32 {
    let dx = (x - gx).abs();
    let dy = (y - gy).abs();
    10 * (dx + dy) - 6 * dx.min(dy)
}
fn facing_of(dx: i32, dy: i32) -> u8 {
    // 0..7
    let ax = dx.abs();
    let ay = dy.abs();
    if ax > ay * 2 { if dx >= 0 { 2 } else { 6 } }
    else if ay > ax * 2 { if dy >= 0 { 4 } else { 0 } }
    else if dx >= 0 && dy < 0 { 1 }
    else if dx >= 0 && dy >= 0 { 3 }
    else if dx < 0 && dy >= 0 { 5 }
    else { 7 }
}
fn point_seg_dist(px: i32, py: i32, ax: i32, ay: i32, bx: i32, by: i32) -> i32 {
    let vx = (bx - ax) as i64;
    let vy = (by - ay) as i64;
    let wx = (px - ax) as i64;
    let wy = (py - ay) as i64;
    let c1 = vx * wx + vy * wy;
    if c1 <= 0 { return dist(px, py, ax, ay); }
    let c2 = vx * vx + vy * vy;
    if c2 <= c1 { return dist(px, py, bx, by); }
    let t = c1 * 1024 / c2.max(1);
    let qx = ax as i64 + vx * t / 1024;
    let qy = ay as i64 + vy * t / 1024;
    dist(px, py, qx as i32, qy as i32)
}

pub const ALL_UPGRADES: [Upgrade; UPGRADE_COUNT] = [
    Upgrade::InfantryWeapons, Upgrade::InfantryArmor, Upgrade::VehicleWeapons, Upgrade::VehiclePlating,
    Upgrade::ShipWeapons, Upgrade::ShipPlating, Upgrade::GroundWeapons, Upgrade::GroundArmor,
    Upgrade::PlasmaShields, Upgrade::AirWeapons, Upgrade::AirArmor, Upgrade::MeleeAttacks,
    Upgrade::MissileAttacks, Upgrade::Carapace, Upgrade::FlyerAttacks, Upgrade::FlyerCarapace,
    Upgrade::Stim, Upgrade::U238, Upgrade::IonThrusters, Upgrade::SiegeTech, Upgrade::SpiderMines,
    Upgrade::Charon, Upgrade::CloakGhost, Upgrade::CloakWraith, Upgrade::Lockdown, Upgrade::Irradiate,
    Upgrade::Emp, Upgrade::Yamato, Upgrade::Restoration, Upgrade::OpticalFlare, Upgrade::LegEnhancements,
    Upgrade::Singularity, Upgrade::ScarabDamage, Upgrade::ReaverCapacity, Upgrade::CarrierCapacity,
    Upgrade::PsionicStorm, Upgrade::Hallucination, Upgrade::Maelstrom, Upgrade::MindControl,
    Upgrade::Stasis, Upgrade::Recall, Upgrade::DisruptionWeb, Upgrade::MetabolicBoost, Upgrade::AdrenalGlands,
    Upgrade::MuscularAugments, Upgrade::GroovedSpines, Upgrade::LurkerAspect, Upgrade::Pneumatized,
    Upgrade::VentralSacs, Upgrade::Antennae, Upgrade::Burrow, Upgrade::Ensnare, Upgrade::Broodling,
    Upgrade::Plague, Upgrade::Consume, Upgrade::Chitinous, Upgrade::Anabolic, Upgrade::DarkSwarmTech,
];

/// Damage helper for tests. Whole points in, whole points out, before 1/256 storage.
pub fn damage_after_armor(damage: i32, armor: i32, dtype: Dmg, size: Size) -> f32 {
    let mut d = (damage - armor).max(0);
    let mult = match (dtype, size) {
        (Dmg::Explosive, Size::Small) => 0.5,
        (Dmg::Explosive, Size::Medium) => 0.75,
        (Dmg::Concussive, Size::Medium) => 0.5,
        (Dmg::Concussive, Size::Large) => 0.25,
        _ => 1.0,
    };
    let mut out = d as f32 * mult;
    if out < 0.5 { out = 0.5; }
    let _ = &mut d;
    out
}
