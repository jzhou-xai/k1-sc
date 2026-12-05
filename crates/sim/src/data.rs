//! Brood War melee data. Times are logical frames on the original clock.
//! Build seconds from Liquipedia are Fastest seconds; frames = round(seconds * 1000 / 42).

#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Race {
    Terran = 0,
    Protoss = 1,
    Zerg = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dmg {
    Normal,
    Explosive,
    Concussive,
    Spell,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Splash {
    None,
    /// Radial: 100% at impact, 50% inside r1, 25% inside r2. Radii in pixels.
    Radial { r1: i16, r2: i16, friendly: bool },
    /// Line splash, full damage, enemies and allies.
    Line { length: i16 },
    /// Mutalisk glaive bounces.
    Bounce,
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub damage: i16,
    pub hits: u8,
    pub dtype: Dmg,
    pub cooldown: u16,
    pub range: i16,
    pub bonus: i16,
    pub splash: Splash,
    pub air: bool,
    pub ground: bool,
}

pub const NO_WEAPON: Weapon = Weapon {
    damage: 0,
    hits: 1,
    dtype: Dmg::Normal,
    cooldown: 0,
    range: 0,
    bonus: 0,
    splash: Splash::None,
    air: false,
    ground: false,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Kind {
    // Terran units
    Scv = 0,
    Marine,
    Firebat,
    Medic,
    Ghost,
    Vulture,
    SiegeTank,
    SiegeTankSieged,
    Goliath,
    Wraith,
    Dropship,
    ScienceVessel,
    Battlecruiser,
    Valkyrie,
    SpiderMine,
    // Protoss units
    Probe,
    Zealot,
    Dragoon,
    HighTemplar,
    DarkTemplar,
    Archon,
    DarkArchon,
    Reaver,
    Shuttle,
    Observer,
    Scout,
    Carrier,
    Arbiter,
    Corsair,
    Interceptor,
    Scarab,
    // Zerg units
    Drone,
    Zergling,
    Overlord,
    Hydralisk,
    Lurker,
    Mutalisk,
    Scourge,
    Queen,
    Ultralisk,
    Defiler,
    Guardian,
    Devourer,
    Broodling,
    InfestedTerran,
    Larva,
    Egg,
    // Terran buildings
    CommandCenter,
    SupplyDepot,
    Refinery,
    Barracks,
    EngineeringBay,
    MissileTurret,
    Academy,
    Bunker,
    Factory,
    MachineShop,
    Armory,
    Starport,
    ControlTower,
    ScienceFacility,
    PhysicsLab,
    CovertOps,
    Comsat,
    NuclearSilo,
    // Protoss buildings
    Nexus,
    Pylon,
    Assimilator,
    Gateway,
    Forge,
    PhotonCannon,
    ShieldBattery,
    CyberneticsCore,
    RoboticsFacility,
    RoboticsSupportBay,
    Observatory,
    CitadelOfAdun,
    TemplarArchives,
    Stargate,
    FleetBeacon,
    ArbiterTribunal,
    // Zerg buildings
    Hatchery,
    Lair,
    Hive,
    Extractor,
    CreepColony,
    SunkenColony,
    SporeColony,
    SpawningPool,
    HydraliskDen,
    EvolutionChamber,
    Spire,
    GreaterSpire,
    QueensNest,
    UltraliskCavern,
    DefilerMound,
    NydusCanal,
    Mineral,
    Geyser,
}

impl Kind {
    pub fn from_u8(v: u8) -> Option<Kind> {
        if (v as usize) < KIND_COUNT {
            Some(ALL_KINDS[v as usize])
        } else {
            None
        }
    }
}

pub const KIND_COUNT: usize = 99;

pub const ALL_KINDS: [Kind; KIND_COUNT] = [
    Kind::Scv, Kind::Marine, Kind::Firebat, Kind::Medic, Kind::Ghost, Kind::Vulture,
    Kind::SiegeTank, Kind::SiegeTankSieged, Kind::Goliath, Kind::Wraith, Kind::Dropship,
    Kind::ScienceVessel, Kind::Battlecruiser, Kind::Valkyrie, Kind::SpiderMine,
    Kind::Probe, Kind::Zealot, Kind::Dragoon, Kind::HighTemplar, Kind::DarkTemplar,
    Kind::Archon, Kind::DarkArchon, Kind::Reaver, Kind::Shuttle, Kind::Observer,
    Kind::Scout, Kind::Carrier, Kind::Arbiter, Kind::Corsair, Kind::Interceptor, Kind::Scarab,
    Kind::Drone, Kind::Zergling, Kind::Overlord, Kind::Hydralisk, Kind::Lurker, Kind::Mutalisk,
    Kind::Scourge, Kind::Queen, Kind::Ultralisk, Kind::Defiler, Kind::Guardian, Kind::Devourer,
    Kind::Broodling, Kind::InfestedTerran, Kind::Larva, Kind::Egg,
    Kind::CommandCenter, Kind::SupplyDepot, Kind::Refinery, Kind::Barracks, Kind::EngineeringBay,
    Kind::MissileTurret, Kind::Academy, Kind::Bunker, Kind::Factory, Kind::MachineShop, Kind::Armory,
    Kind::Starport, Kind::ControlTower, Kind::ScienceFacility, Kind::PhysicsLab, Kind::CovertOps,
    Kind::Comsat, Kind::NuclearSilo,
    Kind::Nexus, Kind::Pylon, Kind::Assimilator, Kind::Gateway, Kind::Forge, Kind::PhotonCannon,
    Kind::ShieldBattery, Kind::CyberneticsCore, Kind::RoboticsFacility, Kind::RoboticsSupportBay,
    Kind::Observatory, Kind::CitadelOfAdun, Kind::TemplarArchives, Kind::Stargate, Kind::FleetBeacon,
    Kind::ArbiterTribunal,
    Kind::Hatchery, Kind::Lair, Kind::Hive, Kind::Extractor, Kind::CreepColony, Kind::SunkenColony,
    Kind::SporeColony, Kind::SpawningPool, Kind::HydraliskDen, Kind::EvolutionChamber, Kind::Spire,
    Kind::GreaterSpire, Kind::QueensNest, Kind::UltraliskCavern, Kind::DefilerMound, Kind::NydusCanal,
    Kind::Mineral, Kind::Geyser,
];

#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub name: &'static str,
    pub race: Race,
    pub building: bool,
    pub worker: bool,
    pub flyer: bool,
    pub bio: bool,
    pub mech: bool,
    pub detector: bool,
    pub size: Size,
    /// Supply in half-units. 2 = 1 supply. Zergling is 1.
    pub supply: i16,
    pub minerals: i16,
    pub gas: i16,
    pub hp: i32,
    pub shield: i32,
    pub armor: i16,
    pub sight: i16,
    /// Pixels per frame * 256.
    pub speed: i32,
    pub build: u16,
    pub tw: u8,
    pub th: u8,
    pub ground: Weapon,
    pub air: Weapon,
    pub caster: bool,
    pub supply_provided: i16,
}

const fn spd(px: f32) -> i32 {
    (px * 256.0) as i32
}

const fn wpn(damage: i16, hits: u8, dtype: Dmg, cd: u16, range_tiles: i16, bonus: i16, air: bool, ground: bool) -> Weapon {
    Weapon {
        damage,
        hits,
        dtype,
        cooldown: cd,
        range: range_tiles * 32,
        bonus,
        splash: Splash::None,
        air,
        ground,
    }
}

fn base(
    name: &'static str,
    race: Race,
    size: Size,
    supply: i16,
    minerals: i16,
    gas: i16,
    hp: i32,
    shield: i32,
    armor: i16,
    sight: i16,
    speed: f32,
    build: u16,
) -> Def {
    Def {
        name,
        race,
        building: false,
        worker: false,
        flyer: false,
        bio: true,
        mech: false,
        detector: false,
        size,
        supply,
        minerals,
        gas,
        hp,
        shield,
        armor,
        sight,
        speed: spd(speed),
        build,
        tw: 1,
        th: 1,
        ground: NO_WEAPON,
        air: NO_WEAPON,
        caster: false,
        supply_provided: 0,
    }
}

pub fn def(kind: Kind) -> &'static Def {
    &DEFS[kind as usize]
}

pub fn frames_from_fastest_seconds(seconds: f32) -> u16 {
    ((seconds * 1000.0) / 42.0).round() as u16
}

// Build times below are already frames.
static DEFS: [Def; KIND_COUNT] = {
    let mut d = [Def {
        name: "",
        race: Race::Terran,
        building: false,
        worker: false,
        flyer: false,
        bio: false,
        mech: false,
        detector: false,
        size: Size::Small,
        supply: 0,
        minerals: 0,
        gas: 0,
        hp: 1,
        shield: 0,
        armor: 0,
        sight: 4,
        speed: 0,
        build: 1,
        tw: 1,
        th: 1,
        ground: NO_WEAPON,
        air: NO_WEAPON,
        caster: false,
        supply_provided: 0,
    }; KIND_COUNT];

    // The const initializer cannot call non-const helpers that allocate, so
    // the table is filled by `init_defs` on first use. See `defs()`.
    d
};

use std::sync::OnceLock;
static TABLE: OnceLock<Vec<Def>> = OnceLock::new();

pub fn defs() -> &'static [Def] {
    TABLE.get_or_init(build_table)
}

pub fn unit_def(kind: Kind) -> &'static Def {
    &defs()[kind as usize]
}

fn put(t: &mut [Def], k: Kind, mut d: Def) {
    d.name = d.name;
    t[k as usize] = d;
}

fn build_table() -> Vec<Def> {
    let mut t = vec![DEFS[0]; KIND_COUNT];

    // --- Terran units ---
    let mut d = base("SCV", Race::Terran, Size::Small, 2, 50, 0, 60, 0, 0, 7, 4.92, 300);
    d.worker = true; d.mech = true; d.bio = false;
    d.ground = wpn(5, 1, Dmg::Normal, 15, 1, 0, false, true);
    put(&mut t, Kind::Scv, d);

    let mut d = base("Marine", Race::Terran, Size::Small, 2, 50, 0, 40, 0, 0, 7, 4.0, 360);
    d.ground = wpn(6, 1, Dmg::Normal, 15, 4, 1, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Marine, d);

    let mut d = base("Firebat", Race::Terran, Size::Small, 2, 50, 25, 50, 0, 1, 7, 4.0, 360);
    d.ground = wpn(8, 2, Dmg::Concussive, 22, 2, 1, false, true);
    d.ground.splash = Splash::Radial { r1: 20, r2: 30, friendly: false };
    put(&mut t, Kind::Firebat, d);

    let mut d = base("Medic", Race::Terran, Size::Small, 2, 50, 25, 60, 0, 1, 9, 4.0, 450);
    d.caster = true;
    put(&mut t, Kind::Medic, d);

    let mut d = base("Ghost", Race::Terran, Size::Small, 2, 25, 75, 45, 0, 0, 9, 4.0, 750);
    d.caster = true;
    d.ground = wpn(10, 1, Dmg::Concussive, 22, 7, 1, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Ghost, d);

    let mut d = base("Vulture", Race::Terran, Size::Medium, 4, 75, 0, 80, 0, 0, 8, 6.4, 450);
    d.mech = true; d.bio = false;
    d.ground = wpn(20, 1, Dmg::Concussive, 30, 5, 2, false, true);
    put(&mut t, Kind::Vulture, d);

    let mut d = base("Siege Tank", Race::Terran, Size::Large, 4, 150, 100, 150, 0, 1, 10, 4.0, 750);
    d.mech = true; d.bio = false;
    d.ground = wpn(30, 1, Dmg::Explosive, 37, 7, 3, false, true);
    put(&mut t, Kind::SiegeTank, d);

    let mut d = base("Siege Tank", Race::Terran, Size::Large, 4, 150, 100, 150, 0, 1, 10, 0.0, 750);
    d.mech = true; d.bio = false;
    d.ground = wpn(70, 1, Dmg::Explosive, 75, 12, 5, false, true);
    d.ground.splash = Splash::Radial { r1: 25, r2: 50, friendly: true };
    put(&mut t, Kind::SiegeTankSieged, d);

    let mut d = base("Goliath", Race::Terran, Size::Large, 4, 100, 50, 125, 0, 1, 8, 4.57, 600);
    d.mech = true; d.bio = false;
    d.ground = wpn(12, 1, Dmg::Normal, 22, 5, 1, false, true);
    d.air = wpn(10, 2, Dmg::Explosive, 22, 5, 2, true, false);
    put(&mut t, Kind::Goliath, d);

    let mut d = base("Wraith", Race::Terran, Size::Large, 4, 150, 100, 120, 0, 0, 7, 6.67, 900);
    d.mech = true; d.bio = false; d.flyer = true; d.caster = true;
    d.ground = wpn(8, 1, Dmg::Normal, 30, 5, 1, false, true);
    d.air = wpn(10, 2, Dmg::Explosive, 22, 5, 1, true, false);
    put(&mut t, Kind::Wraith, d);

    let mut d = base("Dropship", Race::Terran, Size::Large, 4, 100, 100, 150, 0, 1, 8, 5.47, 750);
    d.mech = true; d.bio = false; d.flyer = true;
    put(&mut t, Kind::Dropship, d);

    let mut d = base("Science Vessel", Race::Terran, Size::Large, 4, 100, 225, 200, 0, 1, 10, 5.0, 1200);
    d.mech = true; d.bio = false; d.flyer = true; d.detector = true; d.caster = true;
    put(&mut t, Kind::ScienceVessel, d);

    let mut d = base("Battlecruiser", Race::Terran, Size::Large, 12, 400, 300, 500, 0, 3, 11, 2.5, 2000);
    d.mech = true; d.bio = false; d.flyer = true; d.caster = true;
    d.ground = wpn(25, 1, Dmg::Normal, 30, 6, 3, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Battlecruiser, d);

    let mut d = base("Valkyrie", Race::Terran, Size::Large, 6, 250, 125, 200, 0, 2, 8, 6.6, 750);
    d.mech = true; d.bio = false; d.flyer = true;
    d.air = wpn(6, 8, Dmg::Explosive, 64, 6, 1, true, false);
    d.air.splash = Splash::Radial { r1: 40, r2: 60, friendly: false };
    put(&mut t, Kind::Valkyrie, d);

    let mut d = base("Spider Mine", Race::Terran, Size::Small, 0, 0, 0, 20, 0, 0, 3, 0.0, 1);
    d.mech = true; d.bio = false;
    d.ground = wpn(125, 1, Dmg::Explosive, 1, 1, 0, false, true);
    d.ground.splash = Splash::Radial { r1: 30, r2: 50, friendly: true };
    put(&mut t, Kind::SpiderMine, d);

    // --- Protoss units ---
    let mut d = base("Probe", Race::Protoss, Size::Small, 2, 50, 0, 20, 20, 0, 8, 4.92, 300);
    d.worker = true; d.mech = true; d.bio = false;
    d.ground = wpn(5, 1, Dmg::Normal, 22, 1, 0, false, true);
    put(&mut t, Kind::Probe, d);

    let mut d = base("Zealot", Race::Protoss, Size::Small, 4, 100, 0, 100, 60, 1, 7, 4.0, 600);
    d.ground = wpn(8, 2, Dmg::Normal, 22, 1, 1, false, true);
    put(&mut t, Kind::Zealot, d);

    let mut d = base("Dragoon", Race::Protoss, Size::Large, 4, 125, 50, 100, 80, 1, 8, 5.0, 750);
    d.mech = true; d.bio = false;
    d.ground = wpn(20, 1, Dmg::Explosive, 30, 4, 2, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Dragoon, d);

    let mut d = base("High Templar", Race::Protoss, Size::Small, 4, 50, 150, 40, 40, 0, 7, 3.2, 750);
    d.caster = true;
    put(&mut t, Kind::HighTemplar, d);

    let mut d = base("Dark Templar", Race::Protoss, Size::Small, 4, 125, 100, 80, 40, 1, 7, 4.92, 750);
    d.ground = wpn(40, 1, Dmg::Normal, 30, 1, 3, false, true);
    put(&mut t, Kind::DarkTemplar, d);

    let mut d = base("Archon", Race::Protoss, Size::Large, 8, 0, 0, 10, 350, 0, 8, 4.92, 300);
    d.ground = wpn(30, 1, Dmg::Normal, 20, 2, 3, true, true);
    d.air = d.ground;
    d.ground.splash = Splash::Radial { r1: 15, r2: 30, friendly: false };
    d.air.splash = d.ground.splash;
    put(&mut t, Kind::Archon, d);

    let mut d = base("Dark Archon", Race::Protoss, Size::Large, 8, 0, 0, 25, 200, 1, 10, 4.92, 300);
    d.caster = true;
    put(&mut t, Kind::DarkArchon, d);

    let mut d = base("Reaver", Race::Protoss, Size::Large, 8, 200, 100, 100, 80, 0, 10, 1.78, 1050);
    d.mech = true; d.bio = false;
    d.ground = wpn(100, 1, Dmg::Normal, 60, 8, 0, false, true);
    d.ground.dtype = Dmg::Spell; // scarab damage ignores the usual armor path? Scarabs are explosive splash. Corrected below.
    d.ground.dtype = Dmg::Normal;
    d.ground.splash = Splash::Radial { r1: 30, r2: 60, friendly: true };
    put(&mut t, Kind::Reaver, d);

    let mut d = base("Shuttle", Race::Protoss, Size::Large, 4, 200, 0, 80, 60, 1, 8, 4.43, 900);
    d.mech = true; d.bio = false; d.flyer = true;
    put(&mut t, Kind::Shuttle, d);

    let mut d = base("Observer", Race::Protoss, Size::Small, 2, 25, 75, 40, 20, 0, 9, 3.33, 600);
    d.mech = true; d.bio = false; d.flyer = true; d.detector = true;
    put(&mut t, Kind::Observer, d);

    let mut d = base("Scout", Race::Protoss, Size::Large, 6, 275, 125, 150, 100, 0, 8, 5.0, 1200);
    d.mech = true; d.bio = false; d.flyer = true;
    d.ground = wpn(8, 1, Dmg::Normal, 30, 4, 1, false, true);
    d.air = wpn(14, 2, Dmg::Explosive, 22, 4, 1, true, false);
    put(&mut t, Kind::Scout, d);

    let mut d = base("Carrier", Race::Protoss, Size::Large, 12, 350, 250, 300, 150, 4, 11, 3.33, 2100);
    d.mech = true; d.bio = false; d.flyer = true;
    put(&mut t, Kind::Carrier, d);

    let mut d = base("Arbiter", Race::Protoss, Size::Large, 8, 100, 350, 200, 150, 1, 9, 5.0, 2400);
    d.mech = true; d.bio = false; d.flyer = true; d.caster = true;
    d.ground = wpn(10, 1, Dmg::Explosive, 45, 5, 1, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Arbiter, d);

    let mut d = base("Corsair", Race::Protoss, Size::Medium, 4, 150, 100, 100, 80, 1, 9, 6.67, 600);
    d.mech = true; d.bio = false; d.flyer = true; d.caster = true;
    d.air = wpn(5, 1, Dmg::Explosive, 8, 5, 1, true, false);
    d.air.splash = Splash::Radial { r1: 20, r2: 40, friendly: false };
    put(&mut t, Kind::Corsair, d);

    let mut d = base("Interceptor", Race::Protoss, Size::Small, 0, 25, 0, 40, 40, 0, 6, 13.33, 300);
    d.mech = true; d.bio = false; d.flyer = true;
    d.ground = wpn(6, 1, Dmg::Normal, 30, 4, 1, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Interceptor, d);

    let mut d = base("Scarab", Race::Protoss, Size::Small, 0, 15, 0, 20, 10, 0, 3, 16.0, 105);
    d.mech = true; d.bio = false;
    put(&mut t, Kind::Scarab, d);

    // --- Zerg units ---
    let mut d = base("Drone", Race::Zerg, Size::Small, 2, 50, 0, 40, 0, 0, 7, 4.92, 300);
    d.worker = true;
    d.ground = wpn(5, 1, Dmg::Normal, 22, 1, 0, false, true);
    put(&mut t, Kind::Drone, d);

    let mut d = base("Zergling", Race::Zerg, Size::Small, 1, 25, 0, 35, 0, 0, 5, 5.49, 420);
    d.ground = wpn(5, 1, Dmg::Normal, 8, 1, 1, false, true);
    put(&mut t, Kind::Zergling, d);

    let mut d = base("Overlord", Race::Zerg, Size::Large, 0, 100, 0, 200, 0, 0, 9, 0.83, 600);
    d.flyer = true; d.detector = true; d.supply_provided = 16;
    put(&mut t, Kind::Overlord, d);

    let mut d = base("Hydralisk", Race::Zerg, Size::Medium, 2, 75, 25, 80, 0, 0, 6, 3.66, 420);
    d.ground = wpn(10, 1, Dmg::Explosive, 15, 4, 1, true, true);
    d.air = d.ground;
    put(&mut t, Kind::Hydralisk, d);

    let mut d = base("Lurker", Race::Zerg, Size::Medium, 4, 50, 100, 125, 0, 1, 8, 5.82, 600);
    d.ground = wpn(20, 1, Dmg::Normal, 37, 6, 2, false, true);
    d.ground.splash = Splash::Line { length: 6 * 32 };
    put(&mut t, Kind::Lurker, d);

    let mut d = base("Mutalisk", Race::Zerg, Size::Small, 4, 100, 100, 120, 0, 0, 7, 6.67, 600);
    d.flyer = true;
    d.ground = wpn(9, 1, Dmg::Normal, 30, 3, 1, true, true);
    d.air = d.ground;
    d.ground.splash = Splash::Bounce;
    d.air.splash = Splash::Bounce;
    put(&mut t, Kind::Mutalisk, d);

    let mut d = base("Scourge", Race::Zerg, Size::Small, 1, 12, 38, 25, 0, 0, 5, 6.67, 450);
    d.flyer = true;
    d.air = wpn(110, 1, Dmg::Normal, 1, 1, 0, true, false);
    put(&mut t, Kind::Scourge, d);

    let mut d = base("Queen", Race::Zerg, Size::Medium, 4, 100, 100, 120, 0, 0, 10, 6.67, 750);
    d.flyer = true; d.caster = true;
    put(&mut t, Kind::Queen, d);

    let mut d = base("Ultralisk", Race::Zerg, Size::Large, 8, 200, 200, 400, 0, 1, 7, 5.12, 900);
    d.ground = wpn(20, 1, Dmg::Normal, 15, 1, 3, false, true);
    put(&mut t, Kind::Ultralisk, d);

    let mut d = base("Defiler", Race::Zerg, Size::Medium, 4, 50, 150, 80, 0, 1, 10, 4.0, 750);
    d.caster = true;
    put(&mut t, Kind::Defiler, d);

    let mut d = base("Guardian", Race::Zerg, Size::Large, 4, 50, 100, 150, 0, 2, 11, 2.5, 600);
    d.flyer = true;
    d.ground = wpn(20, 1, Dmg::Normal, 30, 8, 2, false, true);
    put(&mut t, Kind::Guardian, d);

    let mut d = base("Devourer", Race::Zerg, Size::Large, 4, 150, 50, 250, 0, 2, 10, 5.0, 600);
    d.flyer = true;
    d.air = wpn(25, 1, Dmg::Explosive, 100, 6, 2, true, false);
    put(&mut t, Kind::Devourer, d);

    let mut d = base("Broodling", Race::Zerg, Size::Small, 0, 0, 0, 30, 0, 0, 5, 6.0, 1);
    d.ground = wpn(4, 1, Dmg::Normal, 15, 1, 1, false, true);
    put(&mut t, Kind::Broodling, d);

    let mut d = base("Infested Terran", Race::Zerg, Size::Small, 2, 100, 50, 60, 0, 0, 5, 5.82, 600);
    d.ground = wpn(500, 1, Dmg::Explosive, 1, 1, 0, false, true);
    d.ground.splash = Splash::Radial { r1: 20, r2: 40, friendly: true };
    put(&mut t, Kind::InfestedTerran, d);

    let mut d = base("Larva", Race::Zerg, Size::Small, 0, 0, 0, 25, 0, 10, 4, 0.0, 1);
    put(&mut t, Kind::Larva, d);

    let mut d = base("Egg", Race::Zerg, Size::Medium, 0, 0, 0, 200, 0, 10, 4, 0.0, 1);
    put(&mut t, Kind::Egg, d);

    fn bld(name: &'static str, race: Race, min: i16, gas: i16, hp: i32, shield: i32, armor: i16, sight: i16, build: u16, tw: u8, th: u8, supply: i16) -> Def {
        let mut d = base(name, race, Size::Large, 0, min, gas, hp, shield, armor, sight, 0.0, build);
        d.building = true;
        d.bio = false;
        d.mech = race != Race::Zerg;
        d.tw = tw;
        d.th = th;
        d.supply_provided = supply;
        d
    }

    put(&mut t, Kind::CommandCenter, bld("Command Center", Race::Terran, 400, 0, 1500, 0, 1, 10, 1800, 4, 3, 20));
    put(&mut t, Kind::SupplyDepot, bld("Supply Depot", Race::Terran, 100, 0, 500, 0, 1, 8, 600, 3, 2, 16));
    put(&mut t, Kind::Refinery, bld("Refinery", Race::Terran, 100, 0, 750, 0, 1, 8, 600, 4, 2, 0));
    put(&mut t, Kind::Barracks, bld("Barracks", Race::Terran, 150, 0, 1000, 0, 1, 8, 1200, 4, 3, 0));
    put(&mut t, Kind::EngineeringBay, bld("Engineering Bay", Race::Terran, 125, 0, 850, 0, 1, 8, 900, 4, 3, 0));
    let mut mt = bld("Missile Turret", Race::Terran, 75, 0, 200, 0, 0, 11, 450, 2, 2, 0);
    mt.detector = true;
    mt.air = wpn(20, 1, Dmg::Explosive, 15, 7, 0, true, false);
    put(&mut t, Kind::MissileTurret, mt);
    put(&mut t, Kind::Academy, bld("Academy", Race::Terran, 150, 0, 600, 0, 1, 8, 1200, 3, 2, 0));
    put(&mut t, Kind::Bunker, bld("Bunker", Race::Terran, 100, 0, 350, 0, 1, 10, 450, 3, 2, 0));
    put(&mut t, Kind::Factory, bld("Factory", Race::Terran, 200, 100, 1250, 0, 1, 8, 1200, 4, 3, 0));
    put(&mut t, Kind::MachineShop, bld("Machine Shop", Race::Terran, 50, 50, 750, 0, 1, 8, 600, 2, 2, 0));
    put(&mut t, Kind::Armory, bld("Armory", Race::Terran, 100, 50, 750, 0, 1, 8, 1200, 3, 2, 0));
    put(&mut t, Kind::Starport, bld("Starport", Race::Terran, 150, 100, 1300, 0, 1, 10, 1050, 4, 3, 0));
    put(&mut t, Kind::ControlTower, bld("Control Tower", Race::Terran, 50, 50, 500, 0, 1, 10, 600, 2, 2, 0));
    put(&mut t, Kind::ScienceFacility, bld("Science Facility", Race::Terran, 100, 150, 850, 0, 1, 10, 900, 4, 3, 0));
    put(&mut t, Kind::PhysicsLab, bld("Physics Lab", Race::Terran, 50, 50, 600, 0, 1, 10, 600, 2, 2, 0));
    put(&mut t, Kind::CovertOps, bld("Covert Ops", Race::Terran, 50, 50, 750, 0, 1, 10, 600, 2, 2, 0));
    let mut cs = bld("Comsat Station", Race::Terran, 50, 50, 500, 0, 1, 11, 600, 2, 2, 0);
    cs.caster = true;
    put(&mut t, Kind::Comsat, cs);
    put(&mut t, Kind::NuclearSilo, bld("Nuclear Silo", Race::Terran, 100, 100, 600, 0, 1, 10, 1200, 2, 2, 0));

    put(&mut t, Kind::Nexus, bld("Nexus", Race::Protoss, 400, 0, 750, 750, 1, 11, 1800, 4, 3, 18));
    put(&mut t, Kind::Pylon, bld("Pylon", Race::Protoss, 100, 0, 300, 300, 0, 8, 450, 2, 2, 16));
    put(&mut t, Kind::Assimilator, bld("Assimilator", Race::Protoss, 100, 0, 450, 450, 1, 10, 600, 4, 2, 0));
    put(&mut t, Kind::Gateway, bld("Gateway", Race::Protoss, 150, 0, 500, 500, 1, 10, 900, 4, 3, 0));
    put(&mut t, Kind::Forge, bld("Forge", Race::Protoss, 150, 0, 550, 550, 1, 10, 600, 3, 2, 0));
    let mut pc = bld("Photon Cannon", Race::Protoss, 150, 0, 100, 100, 0, 11, 750, 2, 2, 0);
    pc.detector = true;
    pc.ground = wpn(20, 1, Dmg::Normal, 22, 7, 0, true, true);
    pc.air = pc.ground;
    put(&mut t, Kind::PhotonCannon, pc);
    put(&mut t, Kind::ShieldBattery, bld("Shield Battery", Race::Protoss, 100, 0, 200, 200, 1, 10, 450, 3, 2, 0));
    put(&mut t, Kind::CyberneticsCore, bld("Cybernetics Core", Race::Protoss, 200, 0, 500, 500, 1, 10, 900, 3, 2, 0));
    put(&mut t, Kind::RoboticsFacility, bld("Robotics Facility", Race::Protoss, 200, 200, 500, 500, 1, 10, 1200, 3, 2, 0));
    put(&mut t, Kind::RoboticsSupportBay, bld("Robotics Support Bay", Race::Protoss, 150, 100, 450, 450, 1, 10, 450, 3, 2, 0));
    put(&mut t, Kind::Observatory, bld("Observatory", Race::Protoss, 50, 100, 250, 250, 1, 10, 450, 3, 2, 0));
    put(&mut t, Kind::CitadelOfAdun, bld("Citadel of Adun", Race::Protoss, 150, 100, 450, 450, 1, 10, 900, 3, 2, 0));
    put(&mut t, Kind::TemplarArchives, bld("Templar Archives", Race::Protoss, 150, 200, 500, 500, 1, 10, 900, 3, 2, 0));
    put(&mut t, Kind::Stargate, bld("Stargate", Race::Protoss, 150, 150, 600, 600, 1, 10, 1050, 4, 3, 0));
    put(&mut t, Kind::FleetBeacon, bld("Fleet Beacon", Race::Protoss, 300, 200, 500, 500, 1, 10, 900, 3, 2, 0));
    put(&mut t, Kind::ArbiterTribunal, bld("Arbiter Tribunal", Race::Protoss, 200, 150, 500, 500, 1, 10, 900, 3, 2, 0));

    let mut h = bld("Hatchery", Race::Zerg, 300, 0, 1250, 0, 1, 9, 1800, 4, 3, 2);
    h.mech = false; h.bio = true;
    put(&mut t, Kind::Hatchery, h);
    let mut l = bld("Lair", Race::Zerg, 150, 100, 1800, 0, 1, 10, 1500, 4, 3, 2);
    l.mech = false; l.bio = true;
    put(&mut t, Kind::Lair, l);
    let mut hv = bld("Hive", Race::Zerg, 200, 150, 2500, 0, 1, 11, 1800, 4, 3, 2);
    hv.mech = false; hv.bio = true;
    put(&mut t, Kind::Hive, hv);
    let mut ex = bld("Extractor", Race::Zerg, 50, 0, 750, 0, 1, 7, 600, 4, 2, 0);
    ex.mech = false; ex.bio = true;
    put(&mut t, Kind::Extractor, ex);
    let mut cc = bld("Creep Colony", Race::Zerg, 75, 0, 400, 0, 0, 10, 300, 2, 2, 0);
    cc.mech = false; cc.bio = true;
    put(&mut t, Kind::CreepColony, cc);
    let mut su = bld("Sunken Colony", Race::Zerg, 50, 0, 300, 0, 2, 10, 300, 2, 2, 0);
    su.mech = false; su.bio = true;
    su.ground = wpn(40, 1, Dmg::Explosive, 32, 7, 0, false, true);
    put(&mut t, Kind::SunkenColony, su);
    let mut sp = bld("Spore Colony", Race::Zerg, 50, 0, 400, 0, 0, 10, 300, 2, 2, 0);
    sp.mech = false; sp.bio = true; sp.detector = true;
    sp.air = wpn(15, 1, Dmg::Normal, 15, 7, 0, true, false);
    put(&mut t, Kind::SporeColony, sp);
    let mut pool = bld("Spawning Pool", Race::Zerg, 200, 0, 750, 0, 1, 8, 1200, 3, 2, 0);
    pool.mech = false; pool.bio = true;
    put(&mut t, Kind::SpawningPool, pool);
    let mut hd = bld("Hydralisk Den", Race::Zerg, 100, 50, 850, 0, 1, 8, 600, 3, 2, 0);
    hd.mech = false; hd.bio = true;
    put(&mut t, Kind::HydraliskDen, hd);
    let mut ev = bld("Evolution Chamber", Race::Zerg, 75, 0, 750, 0, 1, 8, 600, 3, 2, 0);
    ev.mech = false; ev.bio = true;
    put(&mut t, Kind::EvolutionChamber, ev);
    let mut spi = bld("Spire", Race::Zerg, 200, 150, 600, 0, 1, 8, 1800, 2, 2, 0);
    spi.mech = false; spi.bio = true;
    put(&mut t, Kind::Spire, spi);
    let mut gs = bld("Greater Spire", Race::Zerg, 100, 150, 1000, 0, 1, 8, 1800, 2, 2, 0);
    gs.mech = false; gs.bio = true;
    put(&mut t, Kind::GreaterSpire, gs);
    let mut qn = bld("Queen's Nest", Race::Zerg, 150, 100, 850, 0, 1, 8, 900, 3, 2, 0);
    qn.mech = false; qn.bio = true;
    put(&mut t, Kind::QueensNest, qn);
    let mut uc = bld("Ultralisk Cavern", Race::Zerg, 150, 200, 600, 0, 1, 8, 1200, 3, 2, 0);
    uc.mech = false; uc.bio = true;
    put(&mut t, Kind::UltraliskCavern, uc);
    let mut dm = bld("Defiler Mound", Race::Zerg, 100, 100, 850, 0, 1, 8, 900, 4, 2, 0);
    dm.mech = false; dm.bio = true;
    put(&mut t, Kind::DefilerMound, dm);
    let mut ny = bld("Nydus Canal", Race::Zerg, 150, 0, 250, 0, 1, 8, 600, 2, 2, 0);
    ny.mech = false; ny.bio = true;
    put(&mut t, Kind::NydusCanal, ny);

    let mut m = base("Minerals", Race::Terran, Size::Large, 0, 0, 0, 100000, 0, 0, 0, 0.0, 1);
    m.building = true;
    put(&mut t, Kind::Mineral, m);
    let mut g = base("Vespene Geyser", Race::Terran, Size::Large, 0, 0, 0, 100000, 0, 0, 0, 0.0, 1);
    g.building = true;
    g.tw = 4; g.th = 2;
    put(&mut t, Kind::Geyser, g);

    t
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Upgrade {
    InfantryWeapons = 0,
    InfantryArmor,
    VehicleWeapons,
    VehiclePlating,
    ShipWeapons,
    ShipPlating,
    GroundWeapons,
    GroundArmor,
    PlasmaShields,
    AirWeapons,
    AirArmor,
    MeleeAttacks,
    MissileAttacks,
    Carapace,
    FlyerAttacks,
    FlyerCarapace,
    Stim,
    U238,
    IonThrusters,
    SiegeTech,
    SpiderMines,
    Charon,
    CloakGhost,
    CloakWraith,
    Lockdown,
    Irradiate,
    Emp,
    Yamato,
    Restoration,
    OpticalFlare,
    LegEnhancements,
    Singularity,
    ScarabDamage,
    ReaverCapacity,
    CarrierCapacity,
    PsionicStorm,
    Hallucination,
    Maelstrom,
    MindControl,
    Stasis,
    Recall,
    DisruptionWeb,
    MetabolicBoost,
    AdrenalGlands,
    MuscularAugments,
    GroovedSpines,
    LurkerAspect,
    Pneumatized,
    VentralSacs,
    Antennae,
    Burrow,
    Ensnare,
    Broodling,
    Plague,
    Consume,
    Chitinous,
    Anabolic,
    DarkSwarmTech, // dark swarm is innate to defiler; kept so the table stays explicit
}

pub const UPGRADE_COUNT: usize = 58;

pub struct UpgradeDef {
    pub name: &'static str,
    pub building: Kind,
    pub minerals: i16,
    pub gas: i16,
    pub frames: u16,
    pub max_level: u8,
    pub needs_level2: Option<Kind>,
}

pub fn upgrade_def(u: Upgrade) -> UpgradeDef {
    use Kind::*;
    use Upgrade::*;
    let (name, building, minerals, gas, frames, max_level, needs) = match u {
        InfantryWeapons => ("Infantry Weapons", EngineeringBay, 100, 100, 3990, 3, Some(ScienceFacility)),
        InfantryArmor => ("Infantry Armor", EngineeringBay, 100, 100, 3990, 3, Some(ScienceFacility)),
        VehicleWeapons => ("Vehicle Weapons", Armory, 100, 100, 3990, 3, Some(ScienceFacility)),
        VehiclePlating => ("Vehicle Plating", Armory, 100, 100, 3990, 3, Some(ScienceFacility)),
        ShipWeapons => ("Ship Weapons", Armory, 100, 100, 3990, 3, Some(ScienceFacility)),
        ShipPlating => ("Ship Plating", Armory, 150, 150, 3990, 3, Some(ScienceFacility)),
        GroundWeapons => ("Ground Weapons", Forge, 100, 100, 3990, 3, Some(TemplarArchives)),
        GroundArmor => ("Ground Armor", Forge, 100, 100, 3990, 3, Some(TemplarArchives)),
        PlasmaShields => ("Plasma Shields", Forge, 200, 200, 3990, 3, None),
        AirWeapons => ("Air Weapons", CyberneticsCore, 100, 100, 3990, 3, Some(FleetBeacon)),
        AirArmor => ("Air Armor", CyberneticsCore, 150, 150, 3990, 3, Some(FleetBeacon)),
        MeleeAttacks => ("Melee Attacks", EvolutionChamber, 100, 100, 3990, 3, Some(Lair)),
        MissileAttacks => ("Missile Attacks", EvolutionChamber, 100, 100, 3990, 3, Some(Lair)),
        Carapace => ("Carapace", EvolutionChamber, 150, 150, 3990, 3, Some(Lair)),
        FlyerAttacks => ("Flyer Attacks", Spire, 100, 100, 3990, 3, Some(Lair)),
        FlyerCarapace => ("Flyer Carapace", Spire, 150, 150, 3990, 3, Some(Lair)),
        Stim => ("Stim Packs", Academy, 100, 100, 1200, 1, None),
        U238 => ("U-238 Shells", Academy, 150, 150, 1500, 1, None),
        IonThrusters => ("Ion Thrusters", MachineShop, 100, 100, 1500, 1, None),
        SiegeTech => ("Siege Tech", MachineShop, 150, 150, 1200, 1, None),
        SpiderMines => ("Spider Mines", MachineShop, 100, 100, 1200, 1, None),
        Charon => ("Charon Boosters", MachineShop, 100, 100, 1995, 1, None),
        CloakGhost => ("Personnel Cloaking", CovertOps, 100, 100, 1200, 1, None),
        CloakWraith => ("Cloaking Field", ControlTower, 150, 150, 1500, 1, None),
        Lockdown => ("Lockdown", CovertOps, 200, 200, 1500, 1, None),
        Irradiate => ("Irradiate", ScienceFacility, 200, 200, 1200, 1, None),
        Emp => ("EMP Shockwave", ScienceFacility, 200, 200, 1800, 1, None),
        Yamato => ("Yamato Gun", PhysicsLab, 100, 100, 1800, 1, None),
        Restoration => ("Restoration", Academy, 100, 100, 1200, 1, None),
        OpticalFlare => ("Optical Flare", Academy, 100, 100, 1800, 1, None),
        LegEnhancements => ("Leg Enhancements", CitadelOfAdun, 150, 150, 1995, 1, None),
        Singularity => ("Singularity Charge", CyberneticsCore, 150, 150, 2490, 1, None),
        ScarabDamage => ("Scarab Damage", RoboticsSupportBay, 200, 200, 2490, 1, None),
        ReaverCapacity => ("Reaver Capacity", RoboticsSupportBay, 200, 200, 2490, 1, None),
        CarrierCapacity => ("Carrier Capacity", FleetBeacon, 100, 100, 1500, 1, None),
        PsionicStorm => ("Psionic Storm", TemplarArchives, 200, 200, 1800, 1, None),
        Hallucination => ("Hallucination", TemplarArchives, 150, 150, 1200, 1, None),
        Maelstrom => ("Maelstrom", TemplarArchives, 100, 100, 1500, 1, None),
        MindControl => ("Mind Control", TemplarArchives, 200, 200, 1800, 1, None),
        Stasis => ("Stasis Field", ArbiterTribunal, 150, 150, 1500, 1, None),
        Recall => ("Recall", ArbiterTribunal, 150, 150, 1800, 1, None),
        DisruptionWeb => ("Disruption Web", FleetBeacon, 200, 200, 1200, 1, None),
        MetabolicBoost => ("Metabolic Boost", SpawningPool, 100, 100, 1500, 1, None),
        AdrenalGlands => ("Adrenal Glands", SpawningPool, 200, 200, 1500, 1, None),
        MuscularAugments => ("Muscular Augments", HydraliskDen, 150, 150, 1500, 1, None),
        GroovedSpines => ("Grooved Spines", HydraliskDen, 150, 150, 1500, 1, None),
        LurkerAspect => ("Lurker Aspect", HydraliskDen, 200, 200, 1800, 1, None),
        Pneumatized => ("Pneumatized Carapace", Lair, 150, 150, 1995, 1, None),
        VentralSacs => ("Ventral Sacs", Lair, 200, 200, 2400, 1, None),
        Antennae => ("Antennae", Lair, 150, 150, 1995, 1, None),
        Burrow => ("Burrow", Hatchery, 100, 100, 1200, 1, None),
        Ensnare => ("Ensnare", QueensNest, 100, 100, 1200, 1, None),
        Upgrade::Broodling => ("Spawn Broodling", QueensNest, 100, 100, 1200, 1, None),
        Plague => ("Plague", DefilerMound, 200, 200, 1500, 1, None),
        Consume => ("Consume", DefilerMound, 100, 100, 1500, 1, None),
        Chitinous => ("Chitinous Plating", UltraliskCavern, 150, 150, 1995, 1, None),
        Anabolic => ("Anabolic Synthesis", UltraliskCavern, 200, 200, 1995, 1, None),
        DarkSwarmTech => ("Dark Swarm", DefilerMound, 0, 0, 1, 1, None),
    };
    // Level 2 and 3 cost more. The sim adds the increment when the research starts.
    UpgradeDef { name, building, minerals, gas, frames, max_level, needs_level2: needs }
}

pub fn upgrade_cost(u: Upgrade, next_level: u8) -> (i16, i16, u16) {
    let d = upgrade_def(u);
    if d.max_level == 1 || next_level <= 1 {
        return (d.minerals, d.gas, d.frames);
    }
    // Published increments: most attack/armor lines add 75 minerals and gas, and 300 frames.
    // Ship weapons add 50. Plasma shields add 100. Air armor and zerg carapace add 75.
    let step_m = match u {
        Upgrade::ShipWeapons | Upgrade::GroundWeapons | Upgrade::AirWeapons | Upgrade::MeleeAttacks | Upgrade::MissileAttacks | Upgrade::FlyerAttacks => 50,
        Upgrade::PlasmaShields => 100,
        Upgrade::ShipPlating | Upgrade::AirArmor | Upgrade::Carapace | Upgrade::FlyerCarapace => 75,
        _ => 75,
    };
    let m = d.minerals + step_m * (next_level as i16 - 1);
    let frames = d.frames + 300 * (next_level as u16 - 1);
    (m, m, frames)
}

pub fn producer_of(kind: Kind) -> Option<Kind> {
    use Kind::*;
    Some(match kind {
        Scv => CommandCenter,
        Marine | Firebat | Medic | Ghost => Barracks,
        Vulture | SiegeTank | Goliath => Factory,
        Wraith | Dropship | ScienceVessel | Battlecruiser | Valkyrie => Starport,
        Probe => Nexus,
        Zealot | Dragoon | HighTemplar | DarkTemplar => Gateway,
        Shuttle | Reaver | Observer => RoboticsFacility,
        Scout | Carrier | Arbiter | Corsair => Stargate,
        Drone | Zergling | Overlord | Hydralisk | Mutalisk | Scourge | Queen | Ultralisk | Defiler => Hatchery,
        InfestedTerran => Hatchery,
        _ => return None,
    })
}

pub fn prereqs(kind: Kind) -> &'static [Kind] {
    use Kind::*;
    match kind {
        Firebat | Medic => &[Academy],
        Ghost => &[Academy, CovertOps],
        SiegeTank => &[Factory],
        Goliath => &[Armory],
        Wraith => &[Starport],
        Dropship => &[ControlTower],
        ScienceVessel => &[ScienceFacility, ControlTower],
        Battlecruiser => &[PhysicsLab, ControlTower],
        Valkyrie => &[Armory, ControlTower],
        MachineShop => &[Factory],
        ControlTower => &[Starport],
        PhysicsLab | CovertOps => &[ScienceFacility],
        Comsat | NuclearSilo => &[CommandCenter],
        Factory => &[Barracks],
        Starport => &[Factory],
        Armory => &[Factory],
        ScienceFacility => &[Starport],
        Academy => &[Barracks],
        EngineeringBay | Bunker | MissileTurret => &[Barracks],
        Dragoon => &[CyberneticsCore],
        HighTemplar => &[TemplarArchives],
        DarkTemplar => &[TemplarArchives],
        Reaver | Observer => &[RoboticsFacility],
        Shuttle => &[RoboticsFacility],
        Scout | Corsair => &[Stargate],
        Carrier => &[FleetBeacon],
        Arbiter => &[ArbiterTribunal],
        RoboticsFacility | Stargate => &[CyberneticsCore],
        CitadelOfAdun => &[CyberneticsCore],
        TemplarArchives => &[CitadelOfAdun],
        RoboticsSupportBay | Observatory => &[RoboticsFacility],
        FleetBeacon | ArbiterTribunal => &[Stargate],
        PhotonCannon => &[Forge],
        Zergling => &[SpawningPool],
        Hydralisk => &[HydraliskDen],
        Mutalisk | Scourge => &[Spire],
        Queen => &[QueensNest],
        Ultralisk => &[UltraliskCavern],
        Defiler => &[DefilerMound],
        Lair => &[SpawningPool],
        Hive => &[QueensNest],
        HydraliskDen => &[SpawningPool],
        Spire | QueensNest => &[Lair],
        GreaterSpire => &[Hive],
        UltraliskCavern | DefilerMound => &[Hive],
        SunkenColony | SporeColony => &[CreepColony],
        InfestedTerran => &[DefilerMound],
        _ => &[],
    }
}

pub fn is_townhall(k: Kind) -> bool {
    matches!(k, Kind::CommandCenter | Kind::Nexus | Kind::Hatchery | Kind::Lair | Kind::Hive)
}

pub fn gas_building(race: Race) -> Kind {
    match race {
        Race::Terran => Kind::Refinery,
        Race::Protoss => Kind::Assimilator,
        Race::Zerg => Kind::Extractor,
    }
}

pub fn worker_of(race: Race) -> Kind {
    match race {
        Race::Terran => Kind::Scv,
        Race::Protoss => Kind::Probe,
        Race::Zerg => Kind::Drone,
    }
}

pub fn hall_of(race: Race) -> Kind {
    match race {
        Race::Terran => Kind::CommandCenter,
        Race::Protoss => Kind::Nexus,
        Race::Zerg => Kind::Hatchery,
    }
}

pub fn can_lift(k: Kind) -> bool {
    matches!(
        k,
        Kind::CommandCenter | Kind::Barracks | Kind::EngineeringBay | Kind::Factory | Kind::Starport | Kind::ScienceFacility
    )
}

pub fn speed_ms(speed: u8) -> u32 {
    match speed {
        0 => 167,
        1 => 111,
        2 => 83,
        3 => 67,
        4 => 56,
        5 => 48,
        _ => 42,
    }
}
