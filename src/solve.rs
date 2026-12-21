//! Finds out by trying everything whether a level can be finished, and what in it can be reached.
use crate::level::Level;
use crate::sim::{Ant, Input, HH};
use macroquad::math::{vec2, Vec2};
use std::collections::{HashMap, HashSet};

/// Steps each choice of keys is held for.
pub const HOLD: u32 = 6;
const CELL: f32 = 12.0;

pub struct Reach {
    seen: HashSet<(i32, i32)>,
    /// Keys to hold, `HOLD` steps each, to get from the start to the way out.
    pub way: Option<Vec<Input>>,
    pub states: usize,
    /// The furthest right the ant got.
    pub far: f32,
}

impl Reach {
    /// True if the ant can get within `r` of `p`.
    pub fn near(&self, p: Vec2, r: f32) -> bool {
        let n = (r / CELL).ceil() as i32;
        let (cx, cy) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
        (-n..=n).any(|dx| (-n..=n).any(|dy| self.seen.contains(&(cx + dx, cy + dy)) && vec2((cx + dx) as f32 + 0.5, (cy + dy) as f32 + 0.5).distance(p / CELL) * CELL <= r))
    }
}

pub fn explore(l: &Level) -> Reach {
    const KEYS: [Input; 6] = [
        Input { dir: 1.0, jump: false }, Input { dir: 1.0, jump: true }, Input { dir: 0.0, jump: false },
        Input { dir: 0.0, jump: true }, Input { dir: -1.0, jump: false }, Input { dir: -1.0, jump: true },
    ];
    // Where things move, when the ant gets somewhere matters too.
    let beat = |tick: u32| if l.moving() { tick / 30 % 16 } else { 0 } as u8;
    let key = |a: &Ant, tick: u32| {
        let vy = if a.grounded { 0 } else if a.vel.y < -300.0 { 1 } else if a.vel.y < 0.0 { 2 } else if a.vel.y < 400.0 { 3 } else { 4 };
        let vx = if a.vel.x < -80.0 { 0 } else if a.vel.x > 80.0 { 2 } else { 1 };
        // Where the ant is slow, a coarse grid would take a small step for no step at all.
        let slow = a.climbing || a.sticky || a.slippery;
        let cell = if slow { 3.0 } else { CELL };
        ((a.pos.x / cell).floor() as i32, (a.pos.y / cell).floor() as i32, slow, vy, vx, (a.stun > 0.0) as u8, beat(tick), a.keys)
    };
    let goal = l.exit - vec2(0.0, HH);
    let mut nodes: Vec<(Ant, u32, usize, u8)> = vec![(Ant::at(l.start), 0, usize::MAX, 0)];
    let mut known = HashMap::new();
    known.insert(key(&nodes[0].0, 0), 0usize);
    let mut seen = HashSet::new();
    let (mut at, mut won, mut out) = (0, None, vec![]);
    while at < nodes.len() {
        for (k, input) in KEYS.iter().enumerate() {
            let (mut a, tick) = (nodes[at].0.clone(), nodes[at].1);
            let mut ok = true;
            for s in 0..HOLD {
                out.clear();
                if a.advance(l, tick + s, *input, &mut out).is_some() { ok = false; break; }
                seen.insert(((a.pos.x / CELL).floor() as i32, (a.pos.y / CELL).floor() as i32));
                if won.is_none() && a.pos.distance(goal) < 30.0 { won = Some((at, k as u8)); }
            }
            if !ok { continue; }
            let id = key(&a, tick + HOLD);
            if let std::collections::hash_map::Entry::Vacant(e) = known.entry(id) {
                e.insert(nodes.len());
                nodes.push((a, tick + HOLD, at, k as u8));
            }
        }
        at += 1;
    }
    let way = won.map(|(mut n, last)| {
        let mut keys = vec![KEYS[last as usize]];
        while nodes[n].2 != usize::MAX { keys.push(KEYS[nodes[n].3 as usize]); n = nodes[n].2; }
        keys.reverse();
        keys
    });
    let far = nodes.iter().map(|n| n.0.pos.x).fold(0.0, f32::max);
    Reach { seen, way, states: nodes.len(), far }
}
