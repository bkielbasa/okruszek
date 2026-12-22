//! What a level is made of, and a small kit for building one out of squares.
use macroquad::math::{vec2, Vec2};
use std::f32::consts::TAU;

/// The side of one square.
pub const T: f32 = 48.0;
/// Every level is this many squares high.
pub const ROWS: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile { Empty, Solid, /// Can be jumped through from below.
    Shelf, Water, Thorn, /// Solid and sticky.
    Jam, /// Solid and bouncy.
    Sponge, /// Solid, and blows upwards.
    Fan, /// Solid and slippery.
    Soap, /// Solid, and carries whatever stands on it to the left or to the right.
    BeltLeft, BeltRight, /// Can be climbed.
    Vine, /// Shut until the key with the same number is found.
    Gate(u8) }

impl Tile {
    /// Always in the way. A gate is not counted: see `Level::hard`.
    pub fn solid(self) -> bool { matches!(self, Tile::Solid | Tile::Jam | Tile::Sponge | Tile::Fan | Tile::Soap | Tile::BeltLeft | Tile::BeltRight) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme { Kitchen, Desk, Bath, Garden }

/// Everything that comes and goes does so in this many seconds.
pub const CYCLE: f32 = 4.0;

/// A platform that is there for a while and then is not; `pos` is the middle of its top.
pub struct Blink { pub pos: Vec2, pub width: f32, pub phase: f32 }

impl Blink {
    pub const STAYS: f32 = 2.4;
    pub fn clock(&self, t: f32) -> f32 { (t + self.phase).rem_euclid(CYCLE) }
    pub fn there(&self, t: f32) -> bool { self.clock(t) < Blink::STAYS }
}

/// A jet of steam or water shooting up from `pos` every now and then.
pub struct Jet { pub pos: Vec2, pub height: f32, pub phase: f32 }

impl Jet {
    pub const LASTS: f32 = 1.4;
    pub fn clock(&self, t: f32) -> f32 { (t + self.phase).rem_euclid(CYCLE) }
    pub fn on(&self, t: f32) -> bool { self.clock(t) < Jet::LASTS }
    /// About to go off.
    pub fn warns(&self, t: f32) -> bool { self.clock(t) > CYCLE - 0.7 }
}

/// How many squares up a fan blows.
pub const FAN_REACH: usize = 6;
pub const PLATFORM_THICK: f32 = 14.0;

/// A platform gliding between two places; both are the middle of its top.
pub struct Platform { pub from: Vec2, pub to: Vec2, pub period: f32, pub width: f32 }

impl Platform {
    pub fn at(&self, t: f32) -> Vec2 { self.from.lerp(self.to, 0.5 - 0.5 * (TAU * t / self.period).cos()) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Ladybug, Snail, /// Goes up and down on its thread.
    Spider, /// These three move through the air or on the water, and throw the ant high.
    Duck, Frog, Butterfly }

impl Kind {
    pub fn walks(self) -> bool { matches!(self, Kind::Ladybug | Kind::Snail) }
    /// Hostile ones cost a life when walked into, and are got rid of by jumping on them. The others are only springs.
    pub fn hostile(self) -> bool { matches!(self, Kind::Ladybug | Kind::Snail | Kind::Spider) }
    /// How hard the ant is thrown up after landing on one.
    pub fn spring(self) -> f32 { if matches!(self, Kind::Duck | Kind::Frog | Kind::Butterfly) { 720.0 } else { 600.0 } }
}

/// A creature going to and fro between two places.
pub struct Bug { pub kind: Kind, pub a: Vec2, pub b: Vec2, pub speed: f32 }

impl Bug {
    /// Its middle and which way it faces.
    pub fn at(&self, t: f32) -> (Vec2, f32) {
        let len = self.a.distance(self.b).max(1.0);
        let d = (t * self.speed) % (2.0 * len);
        let (u, dir) = if d < len { (d / len, 1.0) } else { (2.0 - d / len, -1.0) };
        (self.a.lerp(self.b, u), dir * (self.b.x - self.a.x).signum())
    }
}

/// A dripping tap.
pub struct Drip { pub pos: Vec2, pub floor: f32, pub period: f32, pub phase: f32 }

/// How long a drop hangs before it falls.
pub const SWELL: f32 = 0.7;

impl Drip {
    fn clock(&self, t: f32) -> f32 { (t + self.phase).rem_euclid(self.period) }
    /// How big the hanging drop is, 0 to 1.
    pub fn swell(&self, t: f32) -> f32 { (self.clock(t) / SWELL).min(1.0) }
    /// The falling drop, if there is one.
    pub fn drop(&self, t: f32) -> Option<Vec2> {
        let k = self.clock(t) - SWELL;
        let y = self.pos.y + 8.0 + 550.0 * k * k;
        (k >= 0.0 && y < self.floor).then(|| vec2(self.pos.x, y))
    }
}

pub struct Level {
    pub name: (&'static str, &'static str),
    pub theme: Theme,
    pub w: usize,
    pub tiles: Vec<Tile>,
    /// Where the ant's feet are at the start, at each flag and at the way out.
    pub start: Vec2,
    pub exit: Vec2,
    pub flags: Vec<Vec2>,
    pub crumbs: Vec<Vec2>,
    pub berries: Vec<Vec2>,
    pub platforms: Vec<Platform>,
    pub bugs: Vec<Bug>,
    pub drips: Vec<Drip>,
    pub blinks: Vec<Blink>,
    pub jets: Vec<Jet>,
    /// Key number k opens the gates numbered k.
    pub keys: Vec<Vec2>,
}

impl Level {
    /// The square in column `c` and row `r`, rows counted from the top. Beyond the sides is wall; above and below is air.
    pub fn tile(&self, c: i32, r: i32) -> Tile {
        if c < 0 || c >= self.w as i32 { Tile::Solid } else if r < 0 || r >= ROWS as i32 { Tile::Empty } else { self.tiles[r as usize * self.w + c as usize] }
    }
    pub fn at(&self, p: Vec2) -> Tile { self.tile((p.x / T).floor() as i32, (p.y / T).floor() as i32) }
    pub fn width(&self) -> f32 { self.w as f32 * T }
    pub fn height(&self) -> f32 { ROWS as f32 * T }
    /// True if a fan blows at this place.
    pub fn wind(&self, p: Vec2) -> bool {
        let (c, r) = ((p.x / T).floor() as i32, (p.y / T).floor() as i32);
        (1..=FAN_REACH as i32).any(|k| self.tile(c, r + k) == Tile::Fan && (1..k).all(|j| !self.tile(c, r + j).solid()))
    }
    /// A place no ant gets to.
    pub fn nowhere() -> Vec2 { vec2(-1e6, -1e6) }
    /// True if the square is in the way of an ant holding these keys.
    pub fn hard(&self, c: i32, r: i32, keys: u8) -> bool {
        match self.tile(c, r) { Tile::Gate(k) => keys >> k & 1 == 0, t => t.solid() }
    }
    pub fn moving(&self) -> bool { !self.platforms.is_empty() || !self.blinks.is_empty() || !self.jets.is_empty() || self.bugs.iter().any(|b| !b.kind.walks()) }
}

/// Builds a level. Squares are counted from the left and from the bottom, so the floor is row 0.
pub struct Build { l: Level, gates: u8 }

impl Build {
    pub fn new(theme: Theme, name: (&'static str, &'static str), w: usize) -> Build {
        Build { gates: 0, l: Level { name, theme, w, tiles: vec![Tile::Empty; w * ROWS], start: Vec2::ZERO, exit: Vec2::ZERO, flags: vec![], crumbs: vec![], berries: vec![], platforms: vec![], bugs: vec![], drips: vec![], blinks: vec![], jets: vec![], keys: vec![] } }
    }
    fn feet(x: usize, y: usize) -> Vec2 { vec2((x as f32 + 0.5) * T, (ROWS - y) as f32 * T) }
    fn middle(x: f32, y: f32) -> Vec2 { vec2((x + 0.5) * T, (ROWS as f32 - y - 0.5) * T) }
    pub fn fill(mut self, x: usize, y: usize, w: usize, h: usize, t: Tile) -> Build {
        for c in x..(x + w).min(self.l.w) { for r in y..(y + h).min(ROWS) { self.l.tiles[(ROWS - 1 - r) * self.l.w + c] = t; } }
        self
    }
    /// Floor from column `x0` up to but not including `x1`, `top` squares thick.
    pub fn ground(self, x0: usize, x1: usize, top: usize) -> Build { self.fill(x0, 0, x1 - x0, top, Tile::Solid) }
    /// A hole in the floor with water in it.
    pub fn water(self, x0: usize, x1: usize) -> Build { self.fill(x0, 0, x1 - x0, 6, Tile::Empty).fill(x0, 0, x1 - x0, 1, Tile::Water) }
    pub fn block(self, x: usize, y: usize, w: usize, h: usize) -> Build { self.fill(x, y, w, h, Tile::Solid) }
    pub fn shelf(self, x: usize, y: usize, w: usize) -> Build { self.fill(x, y, w, 1, Tile::Shelf) }
    pub fn thorns(self, x: usize, y: usize, w: usize) -> Build { self.fill(x, y, w, 1, Tile::Thorn) }
    pub fn jam(self, x: usize, y: usize, w: usize) -> Build { self.fill(x, y, w, 1, Tile::Jam) }
    pub fn sponge(self, x: usize, y: usize) -> Build { self.fill(x, y, 1, 1, Tile::Sponge) }
    pub fn fan(self, x: usize, y: usize) -> Build { self.fill(x, y, 1, 1, Tile::Fan) }
    pub fn soap(self, x: usize, y: usize, w: usize) -> Build { self.fill(x, y, w, 1, Tile::Soap) }
    /// A belt running to the right if `dir` is positive.
    pub fn belt(self, x: usize, y: usize, w: usize, dir: i32) -> Build { self.fill(x, y, w, 1, if dir > 0 { Tile::BeltRight } else { Tile::BeltLeft }) }
    pub fn vine(self, x: usize, y: usize, h: usize) -> Build { self.fill(x, y, 1, h, Tile::Vine) }
    /// A key; the next gate built is the one it opens.
    pub fn key(mut self, x: usize, y: usize) -> Build { self.l.keys.push(Build::middle(x as f32, y as f32)); self }
    pub fn gate(mut self, x: usize, y: usize, h: usize) -> Build {
        self.gates += 1;
        let k = self.gates - 1;
        self.fill(x, y, 1, h, Tile::Gate(k))
    }
    /// A platform that comes and goes, its top the top of row `y`.
    pub fn blink(mut self, x: usize, y: usize, w: usize, phase: f32) -> Build {
        self.l.blinks.push(Blink { pos: vec2((x as f32 + w as f32 / 2.0) * T, (ROWS - 1 - y) as f32 * T), width: w as f32 * T, phase });
        self
    }
    /// A jet `h` squares high from the floor of row `y`.
    pub fn jet(mut self, x: usize, y: usize, h: usize, phase: f32) -> Build {
        self.l.jets.push(Jet { pos: Build::feet(x, y), height: h as f32 * T, phase });
        self
    }
    /// A creature in the air or on a thread, going between the middles of two squares and back in one cycle.
    pub fn fly(mut self, kind: Kind, x0: usize, y0: usize, x1: usize, y1: usize) -> Build {
        let (a, b) = (Build::middle(x0 as f32, y0 as f32), Build::middle(x1 as f32, y1 as f32));
        self.l.bugs.push(Bug { kind, a, b, speed: a.distance(b) * 2.0 / CYCLE });
        self
    }
    /// A creature swimming between two columns of a pool.
    pub fn swim(mut self, kind: Kind, x0: usize, x1: usize) -> Build {
        let at = |x: usize| vec2((x as f32 + 0.5) * T, (ROWS - 1) as f32 * T + 6.0);
        self.l.bugs.push(Bug { kind, a: at(x0), b: at(x1), speed: at(x0).distance(at(x1)) * 2.0 / CYCLE });
        self
    }
    pub fn start(mut self, x: usize, y: usize) -> Build { self.l.start = Build::feet(x, y); self }
    pub fn exit(mut self, x: usize, y: usize) -> Build { self.l.exit = Build::feet(x, y); self }
    pub fn flag(mut self, x: usize, y: usize) -> Build { self.l.flags.push(Build::feet(x, y)); self }
    pub fn berry(mut self, x: usize, y: usize) -> Build { self.l.berries.push(Build::middle(x as f32, y as f32)); self }
    /// A row of `n` crumbs.
    pub fn crumbs(mut self, x: usize, y: usize, n: usize) -> Build {
        for i in 0..n { self.l.crumbs.push(Build::middle((x + i) as f32, y as f32) + vec2(0.0, 6.0)); }
        self
    }
    /// A platform `w` squares wide whose top is the top of row `y`, gliding `dx` squares right and `dy` up and back.
    pub fn plat(mut self, x: usize, y: usize, w: usize, dx: f32, dy: f32, period: f32) -> Build {
        let from = vec2((x as f32 + w as f32 / 2.0) * T, (ROWS - 1 - y) as f32 * T);
        self.l.platforms.push(Platform { from, to: from + vec2(dx, -dy) * T, period, width: w as f32 * T });
        self
    }
    /// A creature walking between columns `x0` and `x1` on the floor of row `y`.
    pub fn bug(mut self, kind: Kind, x0: usize, x1: usize, y: usize) -> Build {
        let speed = if kind == Kind::Snail { 28.0 } else { 70.0 };
        self.l.bugs.push(Bug { kind, a: Build::feet(x0, y) - vec2(0.0, 13.0), b: Build::feet(x1, y) - vec2(0.0, 13.0), speed });
        self
    }
    /// A tap dripping from the bottom of the given square.
    pub fn drip(mut self, x: usize, y: usize, period: f32, phase: f32) -> Build {
        self.l.drips.push(Drip { pos: Build::feet(x, y), floor: 0.0, period, phase });
        self
    }
    pub fn done(mut self) -> Level {
        let l = &mut self.l;
        l.flags.sort_by(|a, b| a.x.total_cmp(&b.x));
        for k in 0..l.drips.len() {
            let p = l.drips[k].pos;
            let (c, mut r) = ((p.x / T) as i32, (p.y / T) as i32);
            while r < ROWS as i32 && matches!(l.tile(c, r), Tile::Empty | Tile::Thorn) { r += 1; }
            l.drips[k].floor = r as f32 * T + if l.tile(c, r) == Tile::Water { 14.0 } else { 0.0 };
        }
        self.l
    }
}
