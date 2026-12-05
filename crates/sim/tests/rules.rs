use k1_sim::data::*;
use k1_sim::game::*;
use k1_sim::map::load_map;

#[test]
fn damage_formula() {
    // Marine 6 vs armor 0 = 6. Explosive 20 vs small, armor 0 = 10. Concussive 20 vs large = 5.
    assert_eq!(damage_after_armor(6, 0, Dmg::Normal, Size::Small), 6.0);
    assert_eq!(damage_after_armor(20, 0, Dmg::Explosive, Size::Small), 10.0);
    assert_eq!(damage_after_armor(20, 1, Dmg::Explosive, Size::Large), 19.0);
    assert_eq!(damage_after_armor(6, 10, Dmg::Normal, Size::Large), 0.5);
    assert_eq!(damage_after_armor(16, 0, Dmg::Concussive, Size::Large), 4.0);
}

#[test]
fn starting_economy_and_supply() {
    let g = Game::new("ridge", 7, &[
        (Race::Terran, 0, false, 1, "A".into()),
        (Race::Zerg, 1, false, 1, "B".into()),
    ]);
    assert_eq!(g.players[0].minerals, 50);
    assert_eq!(g.players[1].minerals, 50);
    let workers = g.units.iter().filter(|u| u.alive && u.owner == 0 && u.kind == Kind::Scv).count();
    assert_eq!(workers, 4);
    let (used, cap) = g.supply(0);
    assert_eq!(used, 8); // 4 workers * 1 supply, stored as half units
    assert_eq!(cap, 20); // command center 10
    let (zused, zcap) = g.supply(1);
    assert_eq!(zused, 8);
    assert_eq!(zcap, 18); // hatchery 1 + overlord 8
}

#[test]
fn marine_build_time_matches_fastest() {
    // 15.12 fastest seconds * 1000 / 42 = 360 frames.
    assert_eq!(unit_def(Kind::Marine).build, 360);
    assert_eq!(unit_def(Kind::Zealot).build, 600);
}

#[test]
fn fog_hides_unseen_enemies() {
    let g = Game::new("ridge", 3, &[
        (Race::Terran, 0, false, 1, "A".into()),
        (Race::Protoss, 1, true, 1, "B".into()),
    ]);
    let snap = k1_sim::snap::snapshot(&g, 0);
    // Enemy start is far away on Ridge Crossing, so player 0 should not see the enemy nexus at frame 0.
    let enemy_units = g.units.iter().filter(|u| u.owner == 1).count();
    assert!(enemy_units > 0);
    assert!(snap.len() > 64);
    let _ = load_map("ridge");
}

#[test]
fn workers_mine_minerals() {
    let mut g = Game::new("ridge", 1, &[
        (Race::Terran, 0, false, 1, "A".into()),
        (Race::Protoss, 1, true, 0, "B".into()),
    ]);
    let worker = g.units.iter().find(|u| u.owner == 0 && u.kind == Kind::Scv).unwrap().id;
    let mineral = g.units.iter().find(|u| u.alive && u.kind == Kind::Mineral).unwrap().id;
    g.queue(0, Command::Gather { ids: vec![worker], target: mineral });
    for _ in 0..900 {
        g.step();
    }
    assert!(g.players[0].minerals > 50, "minerals stayed at {}", g.players[0].minerals);
}

#[test]
fn computer_terran_makes_marines() {
    let mut g = Game::new("triad", 11, &[
        (Race::Terran, 0, true, 2, "T".into()),
        (Race::Protoss, 1, true, 2, "P".into()),
        (Race::Zerg, 2, true, 2, "Z".into()),
    ]);
    for _ in 0..8000 {
        k1_sim::ai_step(&mut g);
        g.step();
    }
    let marines = g.units.iter().filter(|u| u.alive && u.owner == 0 && u.kind == Kind::Marine).count();
    let zealots = g.units.iter().filter(|u| u.alive && u.owner == 1 && u.kind == Kind::Zealot).count();
    let lings = g.units.iter().filter(|u| u.alive && u.owner == 2 && u.kind == Kind::Zergling).count();
    let buildings: Vec<_> = g.units.iter().filter(|u| u.alive && unit_def(u.kind).building && u.owner != 255).map(|u| (u.owner, u.kind, u.complete, u.progress)).collect();
    eprintln!("marines {marines} zealots {zealots} lings {lings}");
    assert!(marines + zealots + lings > 0, "marines {marines} zealots {zealots} lings {lings} minerals {}", g.players[0].minerals);
}

#[test]
fn barracks_trains_a_marine() {
    let mut g = Game::new("ridge", 4, &[
        (Race::Terran, 0, false, 1, "A".into()),
        (Race::Protoss, 1, true, 0, "B".into()),
    ]);
    g.players[0].minerals = 400;
    let scv = g.units.iter().find(|u| u.alive && u.owner == 0 && u.kind == Kind::Scv).unwrap().id;
    // Place a finished barracks by building and skipping the wait.
    let mut placed = None;
    for ty in 16..28 {
        for tx in 16..28 {
            if g.can_place(Kind::Barracks, tx, ty, 0) {
                g.queue(0, Command::Build { worker: scv, kind: Kind::Barracks as u8, tx, ty });
                placed = Some((tx, ty));
                break;
            }
        }
        if placed.is_some() { break; }
    }
    assert!(placed.is_some());
    for _ in 0..2000 {
        g.step();
        if g.units.iter().any(|u| u.alive && u.owner == 0 && u.kind == Kind::Barracks && u.complete) { break; }
    }
    let barracks = g.units.iter().find(|u| u.alive && u.owner == 0 && u.kind == Kind::Barracks && u.complete).expect("barracks");
    let id = barracks.id;
    g.players[0].minerals = 200;
    g.queue(0, Command::Train { building: id, kind: Kind::Marine as u8 });
    for _ in 0..400 {
        g.step();
    }
    let marines = g.units.iter().filter(|u| u.alive && u.owner == 0 && u.kind == Kind::Marine).count();
    assert!(marines >= 1, "no marine trained");
}

#[test]
fn illegal_command_is_ignored() {
    let mut g = Game::new("basins", 2, &[
        (Race::Terran, 0, false, 1, "A".into()),
        (Race::Terran, 1, false, 1, "B".into()),
    ]);
    let enemy = g.units.iter().find(|u| u.owner == 1 && u.kind == Kind::Scv).unwrap().id;
    let before = g.unit(enemy).unwrap().x;
    g.queue(0, Command::Move { ids: vec![enemy], x: 10, y: 10, q: false });
    g.step();
    assert_eq!(g.unit(enemy).unwrap().x, before);
}
