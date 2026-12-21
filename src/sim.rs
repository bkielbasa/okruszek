//! The ant and the rules of a level.
use crate::level::{Level, Tile, ROWS, T};
#[allow(unused_imports)]
use crate::level::{Blink, Jet};
use macroquad::math::{vec2, Vec2};
use std::rc::Rc;

pub const DT: f32 = 1.0 / 120.0;
/// Half the ant's width and height.
pub const HW: f32 = 12.0;
pub const HH: f32 = 14.0;
const RUN: f32 = 250.0;
const JUMP: f32 = 650.0;
const GRAVITY: f32 = 1900.0;
/// Tries at one stretch before help turns up.
pub const TRIES: u32 = 2;
/// Lives at the start of a level. A strawberry gives one back.
pub const LIVES: u8 = 3;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Input { pub dir: f32, pub jump: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event { Jump, Land, Boing, Bump, Ouch(Vec2), Splash(Vec2), Crumb(Vec2), Berry(Vec2), Flag(Vec2), Key(Vec2), Squash(Vec2), Bubble, Pop(Vec2), /// Out of lives: the level starts again.
    Over, Done }

#[derive(Clone, Debug)]
pub struct Ant {
    /// The middle of the ant.
    pub pos: Vec2,
    pub vel: Vec2,
    pub grounded: bool,
    pub facing: f32,
    /// The platform it stands on.
    pub on: Option<usize>,
    pub sticky: bool,
    pub slippery: bool,
    pub climbing: bool,
    /// One bit for each key found.
    pub keys: u8,
    /// One bit for each creature jumped on.
    pub squashed: u32,
    /// How fast a belt carries it along.
    carry: f32,
    /// Out of control for a moment after walking into a creature.
    pub stun: f32,
    /// How far its legs have walked, for drawing.
    pub walk: f32,
    coyote: f32,
    buffer: f32,
    held: bool,
    /// Thrown up by something, so letting go of the key does not cut the jump short.
    sprung: bool,
}

impl Ant {
    /// An ant standing with its feet at `feet`.
    pub fn at(feet: Vec2) -> Ant {
        Ant { pos: feet - vec2(0.0, HH), vel: Vec2::ZERO, grounded: false, facing: 1.0, on: None, sticky: false, slippery: false, climbing: false, keys: 0, squashed: 0, carry: 0.0, stun: 0.0, walk: 0.0, coyote: 0.0, buffer: 0.0, held: true, sprung: false }
    }

    /// One step of `DT`. Returns the reason if the ant has to go back to the last flag.
    pub fn advance(&mut self, l: &Level, tick: u32, i: Input, out: &mut Vec<Event>) -> Option<Event> {
        let (t0, t1) = (tick as f32 * DT, (tick + 1) as f32 * DT);
        if let Some(p) = self.on.map(|k| &l.platforms[k]) { self.pos += p.at(t1) - p.at(t0); }

        let stunned = self.stun > 0.0;
        self.stun = (self.stun - DT).max(0.0);
        let dir = if stunned { 0.0 } else { i.dir.clamp(-1.0, 1.0) };
        if !stunned {
            let top = if self.sticky { 90.0 } else { RUN };
            let rate = if !self.grounded { 1500.0 } else if self.slippery { 420.0 } else { 2600.0 } * DT;
            self.vel.x += (dir * top - self.vel.x).clamp(-rate, rate);
            if dir != 0.0 { self.facing = dir; }
        }
        if self.grounded { self.walk += self.vel.x.abs() * DT; }

        if i.jump && !self.held && !stunned { self.buffer = 0.12; }
        self.held = i.jump;
        self.buffer -= DT;
        self.coyote = if self.grounded { 0.1 } else { self.coyote - DT };
        if self.buffer > 0.0 && self.coyote > 0.0 {
            self.vel.y = if self.sticky { -400.0 } else { -JUMP };
            (self.grounded, self.on, self.coyote, self.buffer, self.sprung) = (false, None, 0.0, 0.0, false);
            out.push(Event::Jump);
        }
        if !i.jump && !self.sprung && self.vel.y < -220.0 { self.vel.y = -220.0; }

        self.vel.y += GRAVITY * DT;
        if l.wind(self.pos) {
            self.vel.y = (self.vel.y - 2900.0 * DT).max(-360.0);
            self.sprung = true;
        }
        self.vel.y = self.vel.y.min(900.0);
        self.climbing = l.at(self.pos) == Tile::Vine;
        if self.climbing {
            // Up while the jump key is held, slowly down otherwise.
            self.vel = vec2(self.vel.x.clamp(-130.0, 130.0), if i.jump && !stunned { -170.0 } else { 70.0 });
            self.sprung = true;
        }
        let keys = self.keys;
        let hard = |c: i32, r: i32| l.hard(c, r, keys);

        // Sideways, then up or down.
        let along = self.vel.x + self.carry;
        self.pos.x += along * DT;
        let rows = |y: f32| ((y - HH + 0.5) / T).floor() as i32..=((y + HH - 0.5) / T).floor() as i32;
        if along > 0.0 {
            let c = ((self.pos.x + HW) / T).floor() as i32;
            if rows(self.pos.y).any(|r| hard(c, r)) { self.pos.x = c as f32 * T - HW - 0.01; self.vel.x = 0.0; }
        } else if along < 0.0 {
            let c = ((self.pos.x - HW) / T).floor() as i32;
            if rows(self.pos.y).any(|r| hard(c, r)) { self.pos.x = (c + 1) as f32 * T + HW + 0.01; self.vel.x = 0.0; }
        }

        let before = self.pos.y + HH;
        let fall = self.vel.y;
        self.pos.y += self.vel.y * DT;
        let cols = ((self.pos.x - HW + 0.5) / T).floor() as i32..=((self.pos.x + HW - 0.5) / T).floor() as i32;
        let mut landed = None;
        self.on = None;
        if self.vel.y >= 0.0 {
            let r = ((self.pos.y + HH) / T).floor() as i32;
            let top = r as f32 * T;
            let holds = |c: i32| hard(c, r) || l.tile(c, r) == Tile::Shelf && before <= top + 0.5;
            if cols.clone().any(holds) {
                let mid = (self.pos.x / T).floor() as i32;
                landed = Some(if holds(mid) { l.tile(mid, r) } else { cols.clone().find(|c| holds(*c)).map(|c| l.tile(c, r)).unwrap() });
                self.pos.y = top - HH;
            }
            for (k, p) in l.platforms.iter().enumerate() {
                let p = p.at(t1);
                if (self.pos.x - p.x).abs() < l.platforms[k].width / 2.0 + HW - 3.0 && before <= p.y + 6.0 && self.pos.y + HH >= p.y {
                    self.pos.y = p.y - HH;
                    self.on = Some(k);
                    landed = Some(Tile::Shelf);
                }
            }
            for b in l.blinks.iter().filter(|b| b.there(t1)) {
                if (self.pos.x - b.pos.x).abs() < b.width / 2.0 + HW - 3.0 && before <= b.pos.y + 0.5 && self.pos.y + HH >= b.pos.y {
                    self.pos.y = b.pos.y - HH;
                    landed = Some(Tile::Shelf);
                }
            }
        } else {
            let r = ((self.pos.y - HH) / T).floor() as i32;
            if cols.clone().any(|c| hard(c, r)) { self.pos.y = (r + 1) as f32 * T + HH; self.vel.y = 0.0; }
        }
        self.sticky = landed == Some(Tile::Jam);
        self.slippery = landed == Some(Tile::Soap);
        self.carry = match landed { Some(Tile::BeltRight) => 90.0, Some(Tile::BeltLeft) => -90.0, _ => 0.0 };
        for (k, key) in l.keys.iter().enumerate() {
            if self.keys >> k & 1 == 0 && key.distance(self.pos) < 30.0 { self.keys |= 1 << k; out.push(Event::Key(*key)); }
        }
        match landed {
            Some(Tile::Sponge) => {
                self.vel.y = -900.0;
                (self.grounded, self.sprung) = (false, true);
                out.push(Event::Boing);
            }
            Some(_) => {
                if !self.grounded && fall > 350.0 { out.push(Event::Land); }
                self.vel.y = 0.0;
                (self.grounded, self.sprung) = (true, false);
            }
            None => self.grounded = false,
        }

        // Creatures: a spring from above, a nudge from the side.
        let mut bitten = false;
        if self.stun == 0.0 {
            for (k, b) in l.bugs.iter().enumerate() {
                if self.squashed >> k & 1 == 1 { continue; }
                let (c, _) = b.at(t1);
                let d = self.pos - c;
                if d.x.abs() > HW + 17.0 || d.y.abs() > HH + 12.0 { continue; }
                if self.vel.y > 0.0 && d.y < -8.0 {
                    self.vel.y = -b.kind.spring();
                    (self.grounded, self.sprung) = (false, true);
                    if b.kind.hostile() { self.squashed |= 1 << k; out.push(Event::Squash(c)); } else { out.push(Event::Boing); }
                } else if b.kind.hostile() {
                    bitten = true;
                } else {
                    let side = if d.x != 0.0 { d.x.signum() } else { -self.facing };
                    self.vel = vec2(side * 320.0, -260.0);
                    (self.grounded, self.stun) = (false, 0.3);
                    out.push(Event::Bump);
                }
            }
        }

        // Things that send the ant back.
        if bitten { return Some(Event::Ouch(self.pos)); }
        for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let p = self.pos + vec2(dx * (HW - 4.0), dy * (HH - 3.0));
            match l.at(p) {
                Tile::Water if p.y.rem_euclid(T) > 14.0 => return Some(Event::Splash(self.pos)),
                Tile::Thorn if p.y.rem_euclid(T) > T * 0.45 => return Some(Event::Ouch(self.pos)),
                _ => {}
            }
        }
        if l.drips.iter().any(|d| d.drop(t1).is_some_and(|p| (p - self.pos).abs().cmple(vec2(HW + 6.0, HH + 8.0)).all())) { return Some(Event::Splash(self.pos)); }
        let scalds = |j: &Jet| j.on(t1) && (self.pos.x - j.pos.x).abs() < HW + 8.0 && self.pos.y + HH > j.pos.y - j.height && self.pos.y - HH < j.pos.y;
        if l.jets.iter().any(scalds) { return Some(Event::Ouch(self.pos)); }
        if self.pos.y > ROWS as f32 * T + 60.0 { return Some(Event::Ouch(self.pos)); }
        None
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Play, /// Gone in a puff; back at the flag in a moment.
    Poof(f32), /// Carried by a bubble.
    Ride { from: Vec2, to: Vec2, u: f32 }, /// Out of lives; the level starts again in a moment.
    Over(f32), /// At the way out, for this long.
    Done(f32) }

pub struct Game {
    pub level: Rc<Level>,
    pub ant: Ant,
    pub tick: u32,
    pub state: State,
    /// Which crumbs and strawberries are still there.
    pub crumbs: Vec<bool>,
    pub berries: Vec<bool>,
    /// The last flag touched.
    pub flag: Option<usize>,
    /// Failed tries since the last flag, and whether a bubble is waiting to help.
    pub fails: u32,
    pub bubble: bool,
    pub lives: u8,
    pub events: Vec<Event>,
}

impl Game {
    pub fn new(level: Rc<Level>) -> Game {
        let (crumbs, berries) = (vec![true; level.crumbs.len()], vec![true; level.berries.len()]);
        Game { ant: Ant::at(level.start), level, tick: 0, state: State::Play, crumbs, berries, flag: None, fails: 0, bubble: false, lives: LIVES, events: vec![] }
    }
    pub fn time(&self) -> f32 { self.tick as f32 * DT }
    /// Where the ant comes back to.
    pub fn spawn(&self) -> Vec2 { self.flag.map_or(self.level.start, |f| self.level.flags[f]) }
    pub fn bubble_at(&self) -> Vec2 { self.spawn() + vec2(T * 1.3, -92.0) + vec2(0.0, 5.0 * (self.time() * 2.0).sin()) }
    /// Where a bubble takes the ant: the next flag, or the way out.
    pub fn onward(&self) -> Vec2 {
        let next = self.flag.map_or(0, |f| f + 1);
        self.level.flags.get(next).copied().unwrap_or(self.level.exit)
    }
    pub fn crumbs_taken(&self) -> usize { self.crumbs.iter().filter(|c| !**c).count() }
    pub fn berries_taken(&self) -> u8 { self.berries.iter().enumerate().map(|(k, b)| ((!*b) as u8) << k).sum() }
    /// Asks for the helping bubble at once.
    pub fn help(&mut self) { self.bubble = true; }

    pub fn step(&mut self, input: Input) {
        self.tick += 1;
        match self.state {
            State::Play => self.play(input),
            State::Poof(left) => {
                self.state = if left > DT { State::Poof(left - DT) } else {
                    // What was found stays found.
                    self.ant = Ant { keys: self.ant.keys, squashed: self.ant.squashed, ..Ant::at(self.spawn()) };
                    State::Play
                };
            }
            State::Ride { from, to, u } => {
                let len = from.distance(to).max(1.0);
                let u = u + DT * 320.0 / len;
                self.ant.pos = from.lerp(to, u.min(1.0)) - vec2(0.0, (u.min(1.0) * std::f32::consts::PI).sin() * (len * 0.25).min(150.0));
                self.ant.facing = (to.x - from.x).signum();
                self.state = if u < 1.0 { State::Ride { from, to, u } } else {
                    self.events.push(Event::Pop(self.ant.pos));
                    // No gate stands in the way of someone the bubble has helped.
                    self.ant = Ant { keys: u8::MAX, squashed: self.ant.squashed, ..Ant::at(to) };
                    State::Play
                };
            }
            State::Over(left) => {
                if left > DT { self.state = State::Over(left - DT); } else {
                    let tick = self.tick;
                    *self = Game { tick, ..Game::new(self.level.clone()) };
                }
            }
            State::Done(t) => self.state = State::Done(t + DT),
        }
    }

    fn play(&mut self, input: Input) {
        let l = self.level.clone();
        let hurt = self.ant.advance(&l, self.tick - 1, input, &mut self.events);
        let p = self.ant.pos;
        for (k, c) in l.crumbs.iter().enumerate() { if self.crumbs[k] && c.distance(p) < 28.0 { self.crumbs[k] = false; self.events.push(Event::Crumb(*c)); } }
        for (k, c) in l.berries.iter().enumerate() { if self.berries[k] && c.distance(p) < 32.0 { self.berries[k] = false; self.lives = (self.lives + 1).min(LIVES); self.events.push(Event::Berry(*c)); } }
        for (k, f) in l.flags.iter().enumerate() {
            let d = *f - p;
            if self.flag.is_none_or(|now| k > now) && d.x.abs() < 26.0 && d.y > -10.0 && d.y < T * 2.5 {
                (self.flag, self.fails, self.bubble) = (Some(k), 0, false);
                self.events.push(Event::Flag(*f));
            }
        }
        if let Some(e) = hurt {
            self.events.push(e);
            self.fails += 1;
            if self.fails >= TRIES { self.bubble = true; }
            self.lives -= 1;
            self.state = if self.lives == 0 { self.events.push(Event::Over); State::Over(2.2) } else { State::Poof(0.6) };
        } else if (l.exit - vec2(0.0, HH)).distance(p) < 30.0 {
            self.events.push(Event::Done);
            self.state = State::Done(0.0);
        } else if self.bubble && self.bubble_at().distance(p) < 36.0 {
            (self.bubble, self.fails) = (false, 0);
            self.events.push(Event::Bubble);
            self.state = State::Ride { from: p, to: self.onward(), u: 0.0 };
        }
    }
}
