use k1_sim::data::{Kind, Race};
use k1_sim::game::{Command, Game};
use std::time::Instant;

fn main() {
    let slots: Vec<_> = (0..8).map(|i| {
        let race = match i % 3 { 0 => Race::Terran, 1 => Race::Protoss, _ => Race::Zerg };
        (race, i as u8, true, 2, format!("CPU{i}"))
    }).collect();
    let mut g = Game::new("ashring", 99, &slots);
    for p in 0..8u8 {
        let (kind, n) = match g.players[p as usize].race {
            Race::Terran => (Kind::Marine, 180),
            Race::Protoss => (Kind::Zealot, 90),
            Race::Zerg => (Kind::Zergling, 200),
        };
        let sx = g.players[p as usize].start_x;
        let sy = g.players[p as usize].start_y;
        let mut ids = Vec::new();
        for i in 0..n {
            let x = sx + (i % 16) * 12;
            let y = sy + 140 + (i / 16) * 12;
            ids.push(g.debug_spawn(p, kind, x, y));
        }
        g.queue(p, Command::AttackMove { ids, x: 64 * 32, y: 64 * 32 });
    }
    for _ in 0..20 {
        k1_sim::ai_step(&mut g);
        g.step();
    }
    let start = Instant::now();
    let frames = 240;
    for _ in 0..frames {
        k1_sim::ai_step(&mut g);
        g.step();
    }
    let sim_ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    let start = Instant::now();
    for _ in 0..frames {
        for p in 0..8 { let _ = k1_sim::snap::snapshot(&g, p); }
    }
    let snap_ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    println!("sim_ms={sim_ms:.3} snap8_ms={snap_ms:.3}");
    let ms = sim_ms;
    let alive = g.units.iter().filter(|u| u.alive).count();
    println!("stress_ms_per_frame={ms:.3} units={alive}");
    if ms > 8.0 || snap_ms > 2.0 {
        eprintln!("frame budget missed");
        std::process::exit(1);
    }
}
