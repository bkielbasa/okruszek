//! Everything on the screen is drawn here from plain shapes.
use macroquad::prelude::*;
use okruszek::level::{Blink, Kind, Level, Theme, Tile, CYCLE, FAN_REACH, PLATFORM_THICK, ROWS, T};
use okruszek::sim::{Ant, Game, State, HH};
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};

static POLISH: AtomicBool = AtomicBool::new(false);
pub fn set_polish(on: bool) { POLISH.store(on, Ordering::Relaxed); }
pub fn polish() -> bool { POLISH.load(Ordering::Relaxed) }
pub fn tr(en: &'static str, pl: &'static str) -> &'static str { if polish() { pl } else { en } }

pub fn col(hex: u32, a: f32) -> Color { Color::new((hex >> 16 & 255) as f32 / 255.0, (hex >> 8 & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, a) }
pub const INK: u32 = 0x3A2212;
pub const GOLD: u32 = 0xFFD23F;

#[derive(Clone, Copy)]
pub enum Align { Left, Center }

const SIZES: [u16; 3] = [32, 72, 150];

/// Lettering is prepared in a few sizes up front and scaled from there, so that the letter sheet never changes mid-frame.
pub fn prepare(font: &mut Font) {
    font.set_filter(FilterMode::Linear);
    let letters: Vec<char> = (' '..='~').chain("ĄĆĘŁŃÓŚŹŻ".chars()).collect();
    for s in SIZES { font.populate_font_cache(&letters, s); }
}

/// Sizes and places on the screen are given for a window 720 high.
pub fn unit() -> f32 { screen_height() / 720.0 }

/// Lettering with a dark outline.
pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, c: Color, align: Align) {
    let px = size * unit();
    let base = SIZES.into_iter().find(|&b| b as f32 >= px).unwrap_or(SIZES[2]);
    let mut zoom = px / base as f32;
    let mut w = measure_text(s, Some(font), base, zoom).width;
    let room = screen_width() * 0.96;
    if w > room { zoom *= room / w; w = room; }
    let x = match align { Align::Left => x, Align::Center => x - w / 2.0 };
    let o = (px * 0.06).max(1.5);
    let put = |dx: f32, dy: f32, c: Color| draw_text_ex(s, x + dx, y + dy, TextParams { font: Some(font), font_size: base, font_scale: zoom, color: c, ..Default::default() });
    for k in 0..8 { let d = Vec2::from_angle(k as f32 * TAU / 8.0) * o; put(d.x, d.y + o * 0.4, col(INK, c.a)); }
    put(0.0, 0.0, c);
}

fn disc(p: Vec2, r: f32, c: u32) { draw_circle(p.x, p.y, r, col(c, 1.0)); }
/// A filled circle with a dark rim.
fn blob(p: Vec2, r: f32, c: u32) { draw_circle(p.x, p.y, r + 2.0, col(INK, 1.0)); draw_circle(p.x, p.y, r, col(c, 1.0)); }
fn line(a: Vec2, b: Vec2, w: f32, c: u32) { draw_line(a.x, a.y, b.x, b.y, w, col(c, 1.0)); }
fn tri(a: Vec2, b: Vec2, c: Vec2, paint: u32) { draw_triangle(a, b, c, col(paint, 1.0)); }
/// A box with a dark rim.
fn slab(x: f32, y: f32, w: f32, h: f32, c: u32) {
    draw_rectangle(x - 2.0, y - 2.0, w + 4.0, h + 4.0, col(INK, 1.0));
    draw_rectangle(x, y, w, h, col(c, 1.0));
}
fn hash(a: i32, b: i32) -> f32 { let n = (a.wrapping_mul(374761393) ^ b.wrapping_mul(668265263)) as u32; ((n ^ n >> 13).wrapping_mul(1274126177) >> 8) as f32 / 16777216.0 }

pub struct Part { pos: Vec2, vel: Vec2, life: f32, age: f32, size: f32, paint: u32, heavy: bool }

/// Sparks, splashes and puffs.
#[derive(Default)]
pub struct Fx { parts: Vec<Part>, seed: u32 }

impl Fx {
    fn random(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f32 / 16777216.0 }
    pub fn burst(&mut self, pos: Vec2, n: usize, speed: f32, size: f32, life: f32, paint: u32, heavy: bool) {
        for _ in 0..n {
            let (a, v, l) = (self.random() * TAU, self.random(), self.random());
            let up = if heavy { vec2(0.0, -speed * 0.8) } else { Vec2::ZERO };
            self.parts.push(Part { pos, vel: Vec2::from_angle(a) * speed * (0.3 + 0.7 * v) + up, life: life * (0.6 + 0.4 * l), age: 0.0, size, paint, heavy });
        }
    }
    pub fn update(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.age += dt;
            if p.heavy { p.vel.y += 1400.0 * dt; } else { p.vel *= 1.0 - 3.0 * dt; }
            p.pos += p.vel * dt;
        }
        self.parts.retain(|p| p.age < p.life);
    }
    fn draw(&self) {
        for p in &self.parts {
            let k = 1.0 - p.age / p.life;
            draw_circle(p.pos.x, p.pos.y, p.size * (0.4 + 0.6 * k), col(p.paint, k.sqrt()));
        }
    }
}

/// The part of the level the screen shows.
#[derive(Clone, Copy)]
pub struct View { pub mid: Vec2, pub size: Vec2 }

impl View {
    /// Looking at the ant, without ever showing beyond the level.
    pub fn follow(l: &Level, look: Vec2) -> View {
        let size = vec2(600.0 * screen_width() / screen_height(), 600.0);
        let hold = |v: f32, half: f32, all: f32| if all <= half * 2.0 { all / 2.0 } else { v.clamp(half, all - half) };
        View { mid: vec2(hold(look.x, size.x / 2.0, l.width()), hold(look.y, size.y / 2.0, l.height())), size }
    }
    fn set(&self) { set_camera(&Camera2D { target: self.mid, zoom: vec2(2.0 / self.size.x, 2.0 / self.size.y), ..Default::default() }); }
    fn left(&self) -> f32 { self.mid.x - self.size.x / 2.0 }
    fn top(&self) -> f32 { self.mid.y - self.size.y / 2.0 }
}

/// The colours of a room.
struct Look { wall: u32, line: u32, solid: [u32; 2], dash: u32, top: u32, rim: u32, water: u32, wave: u32 }

fn look(t: Theme) -> Look {
    match t {
        Theme::Kitchen => Look { wall: 0xF7E9CC, line: 0xEAD7B0, solid: [0xC08347, 0xB97C42], dash: 0xA56B36, top: 0xE7B56E, rim: 0x5C3317, water: 0x4DB1E6, wave: 0x8FD3F4 },
        Theme::Desk => Look { wall: 0xDDE8F3, line: 0xCBD9E8, solid: [0x6585BC, 0x5E7DB3], dash: 0x4F6CA0, top: 0xF4F0E4, rim: 0x2C3E63, water: 0x4A55B8, wave: 0x7B86E0 },
        Theme::Bath => Look { wall: 0xDAF1EF, line: 0xC2E4E1, solid: [0x8FD0CB, 0x86C8C3], dash: 0x72B4AF, top: 0xFFFFFF, rim: 0x356E6A, water: 0x4DB1E6, wave: 0x8FD3F4 },
        Theme::Garden => Look { wall: 0xBEE6F7, line: 0xBEE6F7, solid: [0x8E5E2E, 0x875828], dash: 0x6E4520, top: 0x62C050, rim: 0x4A2E12, water: 0x4DB1E6, wave: 0x8FD3F4 },
    }
}

fn backdrop(v: View, theme: Theme) {
    let p = look(theme);
    draw_rectangle(v.left(), v.top(), v.size.x, v.size.y, col(p.wall, 1.0));
    // Things a little way off slide by more slowly.
    let slide = v.mid.x * 0.5;
    let first = ((v.left() - slide) / 96.0).floor() as i32;
    if theme == Theme::Garden {
        draw_circle(v.left() + v.size.x * 0.82, v.top() + 90.0, 46.0, col(0xFFF3B0, 1.0));
        draw_circle(v.left() + v.size.x * 0.82, v.top() + 90.0, 36.0, col(0xFFE06B, 1.0));
        for k in first - 4..first + (v.size.x / 96.0) as i32 + 6 {
            let x = k as f32 * 96.0 + slide;
            match k.rem_euclid(7) {
                0 => draw_circle(x, 700.0, 300.0, col(0xA5DB93, 1.0)),
                3 => draw_circle(x, 760.0, 320.0, col(0x8FCF7E, 1.0)),
                5 => for (dx, r) in [(0.0, 26.0), (34.0, 34.0), (72.0, 24.0)] { draw_circle(x + dx, 150.0 + hash(k, 1) * 90.0, r, col(0xFFFFFF, 0.9)); },
                _ => {}
            }
        }
        for k in first..first + (v.size.x / 96.0) as i32 + 2 {
            // Tall grass.
            let x = k as f32 * 96.0 + slide;
            for j in 0..4 { let gx = x + j as f32 * 24.0; draw_triangle(vec2(gx, 680.0), vec2(gx + 14.0, 680.0), vec2(gx + 7.0 + 6.0 * hash(k, j), 560.0 - 50.0 * hash(j, k)), col(0x7CC46B, 1.0)); }
        }
        return;
    }
    for k in first..first + (v.size.x / 96.0) as i32 + 2 {
        let x = k as f32 * 96.0 + slide;
        draw_line(x, v.top(), x, v.top() + v.size.y, 3.0, col(p.line, 1.0));
        match (theme, k.rem_euclid(9)) {
            (Theme::Kitchen, 4) => {
                // A window with a bit of sky.
                let (x, y) = (x + 20.0, 110.0);
                slab(x, y, 250.0, 190.0, 0xFFFFFF);
                draw_rectangle(x + 10.0, y + 10.0, 230.0, 170.0, col(0xA8DDF5, 1.0));
                draw_circle(x + 190.0, y + 55.0, 24.0, col(0xFFF3B0, 1.0));
                draw_circle(x + 70.0, y + 120.0, 22.0, col(0xFFFFFF, 0.9));
                draw_circle(x + 100.0, y + 112.0, 28.0, col(0xFFFFFF, 0.9));
                draw_circle(x + 132.0, y + 124.0, 20.0, col(0xFFFFFF, 0.9));
                draw_rectangle(x + 120.0, y + 10.0, 10.0, 170.0, col(0xFFFFFF, 1.0));
                draw_rectangle(x, y + 190.0, 250.0, 12.0, col(0xD9C39A, 1.0));
            }
            (Theme::Kitchen, 0) => {
                // A shelf of jars.
                let (x, y) = (x + 10.0, 250.0);
                draw_rectangle(x, y, 270.0, 12.0, col(0xD2B78A, 1.0));
                for (j, paint) in [0xE9B4A6u32, 0xBFD9A5, 0xE8D48F].into_iter().enumerate() {
                    let jx = x + 24.0 + j as f32 * 84.0;
                    draw_rectangle(jx, y - 70.0, 56.0, 70.0, col(paint, 1.0));
                    draw_rectangle(jx + 6.0, y - 82.0, 44.0, 14.0, col(0xC9B48C, 1.0));
                    draw_rectangle(jx + 8.0, y - 62.0, 8.0, 44.0, col(0xFFFFFF, 0.4));
                }
            }
            (Theme::Desk, 4) => {
                // A cork board with notes pinned to it.
                let (x, y) = (x + 10.0, 100.0);
                slab(x, y, 280.0, 190.0, 0xC9A77A);
                for (j, paint) in [0xFFF2A1u32, 0xFFC9DE, 0xB8E6C1, 0xBFD9F7].into_iter().enumerate() {
                    let (nx, ny) = (x + 22.0 + (j % 2) as f32 * 130.0 + hash(k, j as i32) * 20.0, y + 18.0 + (j / 2) as f32 * 86.0);
                    draw_rectangle(nx, ny, 96.0, 70.0, col(paint, 1.0));
                    for row in 0..3 { draw_rectangle(nx + 10.0, ny + 22.0 + row as f32 * 13.0, 60.0 + 14.0 * hash(j as i32, row), 3.0, col(0x8C97A8, 0.6)); }
                    draw_circle(nx + 48.0, ny + 8.0, 6.0, col(0xE8453C, 1.0));
                }
            }
            (Theme::Desk, 0) => {
                // Pencils in a cup.
                let (x, y) = (x + 60.0, 330.0);
                for (j, paint) in [0xF2C14Eu32, 0xE8644E, 0x5BA7E0].into_iter().enumerate() {
                    let px = x + 14.0 + j as f32 * 26.0;
                    draw_rectangle(px, y - 120.0 - j as f32 * 14.0, 16.0, 130.0, col(paint, 0.8));
                    draw_triangle(vec2(px, y - 120.0 - j as f32 * 14.0), vec2(px + 16.0, y - 120.0 - j as f32 * 14.0), vec2(px + 8.0, y - 144.0 - j as f32 * 14.0), col(0xEBD3A8, 0.9));
                }
                draw_rectangle(x, y - 60.0, 110.0, 90.0, col(0xA9B9D0, 1.0));
                draw_rectangle(x, y - 60.0, 110.0, 10.0, col(0x93A4BD, 1.0));
            }
            (Theme::Bath, 4) => {
                // A mirror.
                let (x, y) = (x + 120.0, 200.0);
                draw_ellipse(x, y, 96.0, 116.0, 0.0, col(0xFFFFFF, 1.0));
                draw_ellipse(x, y, 84.0, 104.0, 0.0, col(0xBFE4F2, 1.0));
                draw_line(x - 40.0, y - 10.0, x - 5.0, y - 70.0, 10.0, col(0xFFFFFF, 0.6));
                draw_line(x - 14.0, y + 10.0, x + 14.0, y - 38.0, 6.0, col(0xFFFFFF, 0.6));
            }
            (Theme::Bath, 0 | 2 | 6) => {
                for j in 0..4 { let (a, b) = (hash(k, j), hash(j, k)); draw_circle_lines(x + a * 160.0, 120.0 + b * 300.0, 10.0 + a * 16.0, 3.0, col(0xFFFFFF, 0.8)); }
            }
            _ => {}
        }
    }
    for k in 0..(v.size.y / 96.0) as i32 + 2 {
        let y = ((v.top() / 96.0).floor() + k as f32) * 96.0;
        draw_line(v.left(), y, v.left() + v.size.x, y, 3.0, col(p.line, 1.0));
    }
}

fn tiles(l: &Level, v: View, time: f32, keys: u8) {
    let p = look(l.theme);
    let (c0, c1) = ((v.left() / T).floor() as i32, ((v.left() + v.size.x) / T).ceil() as i32);
    for c in c0..=c1 {
        for r in 0..ROWS as i32 {
            if c < 0 || c >= l.w as i32 { continue; }
            let (x, y) = (c as f32 * T, r as f32 * T);
            let open = |dc: i32, dr: i32| !l.tile(c + dc, r + dr).solid();
            let rim = |paint: u32| {
                if open(0, -1) { draw_rectangle(x, y, T, 3.0, col(paint, 1.0)); }
                if open(-1, 0) && c > 0 { draw_rectangle(x, y, 3.0, T, col(paint, 1.0)); }
                if open(1, 0) && c < l.w as i32 - 1 { draw_rectangle(x + T - 3.0, y, 3.0, T, col(paint, 1.0)); }
                if open(0, 1) && r < ROWS as i32 - 1 { draw_rectangle(x, y + T - 3.0, T, 3.0, col(paint, 1.0)); }
            };
            match l.tile(c, r) {
                Tile::Empty => {}
                Tile::Solid | Tile::Jam => {
                    draw_rectangle(x, y, T, T, col(p.solid[((c + r) % 2) as usize], 1.0));
                    for k in 0..3 { let h = hash(c * 3 + k, r); draw_rectangle(x + 4.0 + h * 26.0, y + 9.0 + k as f32 * 13.0, 14.0, 2.5, col(p.dash, 1.0)); }
                    if open(0, -1) {
                        draw_rectangle(x, y, T, 11.0, col(p.top, 1.0));
                        if l.theme == Theme::Garden { for k in 0..4 { let gx = x + k as f32 * 12.0; tri(vec2(gx, y + 11.0), vec2(gx + 12.0, y + 11.0), vec2(gx + 6.0, y + 17.0 + 4.0 * hash(c, k)), p.top); } }
                    }
                    rim(p.rim);
                    if l.tile(c, r) == Tile::Jam {
                        draw_rectangle(x, y - 3.0, T, 15.0, col(0xD2264B, 1.0));
                        for k in 0..3 { let h = hash(c, k); disc(vec2(x + 8.0 + k as f32 * 16.0, y + 11.0 + h * 6.0), 6.0 + h * 2.0, 0xD2264B); }
                        draw_rectangle(x + 6.0, y - 1.0, 14.0, 3.0, col(0xFF8FA5, 1.0));
                        draw_rectangle(x + 28.0, y, 8.0, 3.0, col(0xFF8FA5, 1.0));
                    }
                }
                Tile::Soap => {
                    draw_rectangle(x, y, T, T, col(0xF7B4D0, 1.0));
                    draw_rectangle(x, y, T, 12.0, col(0xFFE3EE, 1.0));
                    draw_rectangle(x + 6.0, y + 3.0, 20.0, 3.0, col(0xFFFFFF, 1.0));
                    for k in 0..3 { let h = hash(c + k, 11); draw_circle_lines(x + 8.0 + h * 30.0, y + 22.0 + hash(k, c) * 18.0, 3.0 + h * 3.0, 1.5, col(0xFFFFFF, 0.9)); }
                    rim(0x9C4F73);
                }
                Tile::BeltLeft | Tile::BeltRight => {
                    let dir = if l.tile(c, r) == Tile::BeltRight { 1.0 } else { -1.0 };
                    draw_rectangle(x, y, T, T, col(0x4A5362, 1.0));
                    draw_rectangle(x, y, T, 13.0, col(0x2F3642, 1.0));
                    // Arrows running the way the belt goes.
                    for k in 0..2 {
                        let u = ((time * 1.9 * dir + k as f32 * 0.5).rem_euclid(1.0)) * T;
                        let (ax, tip) = (x + u, x + u + 9.0 * dir);
                        if tip > x + 2.0 && tip < x + T - 2.0 && ax > x + 2.0 && ax < x + T - 2.0 { tri(vec2(ax, y + 2.0), vec2(ax, y + 11.0), vec2(tip, y + 6.5), GOLD); }
                    }
                    for k in 0..2 { disc(vec2(x + 12.0 + k as f32 * 24.0, y + 30.0), 7.0, 0x2F3642); disc(vec2(x + 12.0 + k as f32 * 24.0, y + 30.0), 3.0, 0x8D97A6); }
                    rim(0x1E232C);
                }
                Tile::Vine => {
                    let sway = |yy: f32| 4.0 * ((y + yy) * 0.05).sin();
                    let green = l.theme == Theme::Garden;
                    for k in 0..4 {
                        let (a, b) = (k as f32 * 12.0, k as f32 * 12.0 + 12.0);
                        line(vec2(x + 24.0 + sway(a), y + a), vec2(x + 24.0 + sway(b), y + b), 7.0, INK);
                    }
                    for k in 0..4 {
                        let (a, b) = (k as f32 * 12.0, k as f32 * 12.0 + 12.0);
                        line(vec2(x + 24.0 + sway(a), y + a), vec2(x + 24.0 + sway(b), y + b), 4.0, if green { 0x4FA35A } else { 0xC9A26B });
                    }
                    if green {
                        let side = if (c + r) % 2 == 0 { 1.0 } else { -1.0 };
                        let at = vec2(x + 24.0 + sway(24.0), y + 24.0);
                        tri(at, at + vec2(18.0 * side, -8.0), at + vec2(14.0 * side, 8.0), 0x6CC47A);
                    } else {
                        disc(vec2(x + 24.0 + sway(24.0), y + 24.0), 4.5, 0xA9824F);
                    }
                }
                Tile::Gate(k) => {
                    let paint = [GOLD, 0x6CC6F2, 0xFF8FA5, 0x9BE38A][k as usize % 4];
                    if keys >> k & 1 == 1 {
                        // Open: only the posts are left.
                        if l.tile(c, r + 1).solid() { draw_rectangle(x + 4.0, y + T - 8.0, T - 8.0, 8.0, col(paint, 0.5)); }
                    } else {
                        for b in 0..3 { slab(x + 6.0 + b as f32 * 14.0, y, 8.0, T, 0x8D97A6); }
                        draw_rectangle(x + 2.0, y + 18.0, T - 4.0, 8.0, col(INK, 1.0));
                        draw_rectangle(x + 4.0, y + 20.0, T - 8.0, 4.0, col(paint, 1.0));
                        if !matches!(l.tile(c, r - 1), Tile::Gate(_)) { blob(vec2(x + T / 2.0, y + 22.0), 9.0, paint); disc(vec2(x + T / 2.0, y + 22.0), 3.0, INK); }
                    }
                }
                Tile::Sponge => {
                    if l.theme == Theme::Garden {
                        // A mushroom.
                        draw_rectangle(x + 14.0, y + 14.0, 20.0, T - 14.0, col(0xF3E6CF, 1.0));
                        draw_rectangle(x + 14.0, y + 14.0, 3.0, T - 14.0, col(INK, 1.0));
                        draw_rectangle(x + 31.0, y + 14.0, 3.0, T - 14.0, col(INK, 1.0));
                        draw_rectangle(x - 3.0, y - 2.0, T + 6.0, 20.0, col(INK, 1.0));
                        draw_rectangle(x, y, T, 16.0, col(0xE8453C, 1.0));
                        for k in 0..3 { disc(vec2(x + 9.0 + k as f32 * 15.0, y + 8.0), 3.5, 0xFFFFFF); }
                    } else {
                        let (body, holes, top, shine) = if l.theme == Theme::Desk { (0xF29BB2, 0xDB7F99, 0x6C8FD6, 0x9DB6E8) } else { (0xF6D24A, 0xD9AE2B, 0x55AD62, 0x7CCB85) };
                        draw_rectangle(x, y, T, T, col(body, 1.0));
                        for k in 0..6 { let (a, b) = (hash(c + k, 7), hash(c, k + 9)); disc(vec2(x + 7.0 + a * 34.0, y + 17.0 + b * 25.0), 2.5 + a * 2.5, holes); }
                        draw_rectangle(x, y, T, 11.0, col(top, 1.0));
                        for k in 0..4 { draw_rectangle(x + 4.0 + k as f32 * 11.0, y + 3.0, 6.0, 2.5, col(shine, 1.0)); }
                        rim(p.rim);
                    }
                }
                Tile::Fan => {
                    draw_rectangle(x, y, T, T, col(0x8D97A6, 1.0));
                    draw_rectangle(x + 5.0, y + 14.0, T - 10.0, T - 20.0, col(0x6C7686, 1.0));
                    for k in 0..4 { draw_rectangle(x + 9.0, y + 19.0 + k as f32 * 6.0, T - 18.0, 2.5, col(0x4A5362, 1.0)); }
                    rim(0x343B47);
                    let spin = (time * 22.0).sin();
                    draw_ellipse(x + T / 2.0, y + 3.0, 20.0 * spin.abs().max(0.15), 5.0, 0.0, col(0xE9EEF5, 1.0));
                    disc(vec2(x + T / 2.0, y + 3.0), 4.0, 0x343B47);
                    // The wind above.
                    let reach = (1..=FAN_REACH as i32).take_while(|k| !l.tile(c, r - k).solid()).count() as f32 * T;
                    for k in 0..5 {
                        let u = (time * 0.9 + hash(c, k) + k as f32 * 0.2).fract();
                        let (sx, sy) = (x + 6.0 + hash(k, c) * 36.0, y - u * reach);
                        draw_line(sx, sy, sx, sy - 22.0, 3.0, col(if l.theme == Theme::Kitchen { 0xFFFFFF } else { 0x7FA6C9 }, 0.6 * (1.0 - u) * (u * 8.0).min(1.0)));
                    }
                }
                Tile::Shelf => {
                    if l.theme == Theme::Garden {
                        // A leaf.
                        draw_rectangle(x - 2.0, y - 1.0, T + 4.0, 13.0, col(INK, 1.0));
                        draw_rectangle(x, y + 1.0, T, 9.0, col(0x58B455, 1.0));
                        draw_rectangle(x, y + 5.0, T, 2.0, col(0x3F8F45, 1.0));
                    } else {
                        tri(vec2(x + 6.0, y + 12.0), vec2(x + 18.0, y + 12.0), vec2(x + 6.0, y + 26.0), 0x8A5A2B);
                        slab(x, y + 1.0, T, 11.0, if l.theme == Theme::Bath { 0xFFFFFF } else { 0xE2AE68 });
                        draw_rectangle(x + 4.0, y + 3.0, T - 8.0, 2.5, col(if l.theme == Theme::Bath { 0xD7ECEA } else { 0xF3CB8E }, 1.0));
                    }
                }
                Tile::Water => {
                    draw_rectangle(x, y + 14.0, T, T - 14.0, col(p.water, 0.92));
                    for k in 0..4 {
                        let wx = x + k as f32 * 12.0 + 6.0;
                        draw_circle(wx, y + 15.0 + 2.5 * (time * 3.0 + wx * 0.05).sin(), 7.0, col(p.wave, 1.0));
                    }
                    draw_rectangle(x + 10.0 + 14.0 * hash(c, 3), y + 30.0, 12.0, 2.5, col(0xFFFFFF, 0.45));
                }
                Tile::Thorn => {
                    let (body, tip) = match l.theme { Theme::Garden => (0x4FA35A, 0x2F7A3C), Theme::Desk => (0xC9D1DC, 0xE8453C), _ => (0xE9E4DA, 0xE8453C) };
                    for k in 0..3 {
                        let bx = x + 2.0 + k as f32 * 15.0;
                        tri(vec2(bx - 1.0, y + T), vec2(bx + 15.0, y + T), vec2(bx + 7.0, y + 14.0), INK);
                        tri(vec2(bx + 2.0, y + T), vec2(bx + 12.0, y + T), vec2(bx + 7.0, y + 20.0), body);
                        tri(vec2(bx + 4.6, y + 30.0), vec2(bx + 9.4, y + 30.0), vec2(bx + 7.0, y + 20.0), tip);
                    }
                }
            }
        }
    }
}

fn crumb(p: Vec2, time: f32, k: usize) {
    let p = p + vec2(0.0, 3.0 * (time * 3.0 + k as f32).sin());
    blob(p, 7.5, 0xF4C24F);
    disc(p + vec2(-2.5, -2.5), 2.6, 0xFFE9A8);
    disc(p + vec2(3.0, 2.0), 1.4, 0xC78F2A);
}

pub fn berry(p: Vec2, r: f32, found: bool) {
    let s = r / 14.0;
    let at = |x: f32, y: f32| p + vec2(x, y) * s;
    if !found {
        draw_circle(p.x, p.y - 2.0 * s, 13.0 * s, col(INK, 0.35));
        draw_triangle(at(-13.0, 0.0), at(13.0, 0.0), at(0.0, 17.0), col(INK, 0.35));
        return;
    }
    draw_circle(p.x, p.y - 2.0 * s, 15.0 * s, col(INK, 1.0));
    tri(at(-15.5, 1.0), at(15.5, 1.0), at(0.0, 20.0), INK);
    disc(at(0.0, -2.0), 13.0 * s, 0xE8344A);
    tri(at(-12.5, 1.0), at(12.5, 1.0), at(0.0, 17.0), 0xE8344A);
    for (x, y) in [(-5.0, -3.0), (4.0, -1.0), (-1.0, 5.0), (6.0, -7.0), (-7.0, 3.0)] { disc(at(x, y), 1.5 * s, 0xFFE08A); }
    tri(at(-9.0, -12.0), at(0.0, -9.0), at(-2.0, -17.0), 0x4FA35A);
    tri(at(9.0, -12.0), at(0.0, -9.0), at(2.0, -17.0), 0x4FA35A);
    tri(at(-5.0, -10.0), at(5.0, -10.0), at(0.0, -19.0), 0x6CC47A);
}

fn flag(feet: Vec2, up: bool, time: f32) {
    line(feet, feet - vec2(0.0, 74.0), 6.0, INK);
    line(feet, feet - vec2(0.0, 73.0), 3.0, 0xD8DEE6);
    let top = feet - vec2(0.0, 72.0);
    let wave = if up { 5.0 * (time * 6.0).sin() } else { 0.0 };
    let (a, b, c) = (top, top + vec2(0.0, 26.0), top + vec2(34.0, 13.0 + wave));
    tri(a - vec2(0.0, 3.0), b + vec2(0.0, 3.0), c + vec2(5.0, 0.0), INK);
    tri(a, b, c, if up { 0x4CC265 } else { 0xB9C0CA });
    blob(top, 3.5, GOLD);
}

fn anthill(feet: Vec2, time: f32) {
    for (dx, r, paint) in [(-34.0, 26.0, 0x9A6534u32), (34.0, 24.0, 0x9A6534), (0.0, 44.0, 0xB07A40)] {
        draw_circle(feet.x + dx, feet.y, r + 2.5, col(INK, 1.0));
        draw_circle(feet.x + dx, feet.y, r, col(paint, 1.0));
    }
    draw_rectangle(feet.x - 64.0, feet.y, 128.0, 50.0, col(0xC08347, 1.0));
    draw_rectangle(feet.x - 64.0, feet.y, 128.0, 11.0, col(0xE7B56E, 1.0));
    draw_ellipse(feet.x, feet.y - 9.0, 15.0, 18.0, 0.0, col(0x2A160A, 1.0));
    for k in 0..5 { let h = hash(k, 5); disc(feet + vec2(-30.0 + k as f32 * 15.0, -20.0 - h * 16.0), 2.0, 0x8A5A2B); }
    // A little flag on top.
    let top = feet - vec2(0.0, 44.0);
    line(top, top - vec2(0.0, 34.0), 3.0, INK);
    tri(top - vec2(0.0, 34.0), top - vec2(0.0, 18.0), top + vec2(22.0, -26.0 + 3.0 * (time * 5.0).sin()), 0xE8453C);
}

pub fn ant(a: &Ant, time: f32) { ant_at(a.pos, a.facing, a.walk, a.grounded, a.vel, time); }

pub fn ant_at(p: Vec2, f: f32, walk: f32, grounded: bool, vel: Vec2, time: f32) {
    let at = |x: f32, y: f32| p + vec2(x * f, y);
    let bob = if grounded { (walk * 0.22).sin().abs() * 1.5 } else { 0.0 };
    // Legs first, so the body covers where they join.
    for k in 0..3 {
        let hip = at(-6.0 + k as f32 * 6.0, 4.0 - bob);
        let foot = if grounded {
            let swing = (walk * 0.22 + k as f32 * 2.1).sin();
            at(-9.0 + k as f32 * 8.0 + swing * 5.0, HH - (swing * 0.9).max(0.0) * 3.0)
        } else {
            at(-8.0 + k as f32 * 7.0 - (vel.y * 0.004).clamp(-3.0, 3.0), HH - 4.0)
        };
        let knee = (hip + foot) / 2.0 + vec2(if k == 0 { -4.0 } else { 3.0 } * f, -3.0);
        line(hip, knee, 3.0, INK);
        line(knee, foot, 3.0, INK);
    }
    blob(at(-11.0, 2.0 - bob), 8.5, 0x8C4420);
    disc(at(-13.0, -1.0 - bob), 3.0, 0xB5673A);
    blob(at(-1.0, 1.0 - bob), 6.0, 0x9A4E26);
    let head = at(9.0, -4.0 - bob);
    for (dx, lean) in [(1.0, 9.0), (-3.0, 5.0)] {
        let (root, tip) = (head + vec2(dx * f, -6.0), head + vec2((dx + lean) * f, -17.0 + 1.5 * (time * 5.0 + dx).sin()));
        line(root, tip, 2.5, INK);
        disc(tip, 2.6, INK);
    }
    blob(head, 8.5, 0x9A4E26);
    let eye = head + vec2(3.0 * f, -1.5);
    let blink = (time * 0.7).fract() > 0.96;
    if blink { line(eye - vec2(3.0, 0.0), eye + vec2(3.0, 0.0), 2.0, INK); } else {
        disc(eye, 3.8, 0xFFFFFF);
        disc(eye + vec2(1.2 * f, 0.3), 2.0, 0x1B0E06);
    }
    line(head + vec2(2.0 * f, 4.5), head + vec2(6.0 * f, 3.5), 1.8, INK);
}

fn bug(kind: Kind, p: Vec2, dir: f32, time: f32) {
    let at = |x: f32, y: f32| p + vec2(x * dir, y);
    match kind {
        Kind::Ladybug => {
            for k in 0..3 { let s = (time * 12.0 + k as f32 * 2.0).sin() * 3.0; line(at(-8.0 + k as f32 * 8.0, 6.0), at(-9.0 + k as f32 * 8.0 + s, 13.0), 2.5, INK); }
            blob(at(13.0, 3.0), 6.5, 0x2B2B2B);
            disc(at(15.5, 1.0), 2.2, 0xFFFFFF);
            draw_circle(p.x, p.y, 16.0, col(INK, 1.0));
            draw_circle(p.x, p.y, 14.0, col(0xE8372F, 1.0));
            draw_rectangle(p.x - 17.0, p.y + 7.0, 34.0, 10.0, col(0xF7E9CC, 0.0));
            line(at(0.0, -13.0), at(0.0, 8.0), 2.0, INK);
            for (x, y) in [(-7.0, -4.0), (6.0, -6.0), (-5.0, 4.0), (7.0, 3.0)] { disc(at(x, y), 2.6, 0x2B2B2B); }
        }
        Kind::Snail => {
            let stretch = 2.0 * (time * 3.0).sin();
            draw_rectangle(p.x - 19.0 - stretch, p.y + 4.0, 38.0 + stretch * 2.0, 10.0, col(INK, 1.0));
            draw_rectangle(p.x - 17.0 - stretch, p.y + 6.0, 34.0 + stretch * 2.0, 6.0, col(0xE9C98F, 1.0));
            blob(at(15.0 + stretch, 2.0), 6.0, 0xE9C98F);
            for dx in [12.0, 18.0] { line(at(dx + stretch, -2.0), at(dx + 2.0 + stretch, -12.0), 2.5, INK); disc(at(dx + 2.0 + stretch, -12.0), 2.6, INK); }
            blob(at(-3.0, -4.0), 13.0, 0xC98B4B);
            draw_circle_lines(p.x - 3.0 * dir, p.y - 4.0, 8.0, 2.5, col(0x8A5A2B, 1.0));
            disc(at(-3.0, -4.0), 3.0, 0x8A5A2B);
        }
        Kind::Spider => {
            for side in [-1.0, 1.0] {
                for k in 0..4 {
                    let s = (time * 6.0 + k as f32).sin() * 2.0;
                    let knee = p + vec2(side * (13.0 + k as f32 * 2.0), -9.0 + k as f32 * 5.0 + s);
                    line(p + vec2(side * 6.0, 0.0), knee, 2.5, INK);
                    line(knee, knee + vec2(side * 5.0, 9.0), 2.5, INK);
                }
            }
            blob(p, 11.0, 0x3B3B4D);
            for side in [-1.0, 1.0] { disc(p + vec2(side * 4.5, 2.0), 3.6, 0xFFFFFF); disc(p + vec2(side * 4.5, 3.0), 1.8, 0x1B0E06); }
        }
        Kind::Duck => {
            let bob = 2.0 * (time * 3.0).sin();
            let at = |x: f32, y: f32| p + vec2(x * dir, y + bob);
            draw_ellipse(p.x, p.y + bob + 2.0, 21.0, 14.0, 0.0, col(INK, 1.0));
            draw_ellipse(p.x, p.y + bob + 2.0, 19.0, 12.0, 0.0, col(0xFFD93B, 1.0));
            tri(at(-16.0, -2.0), at(-26.0, -10.0), at(-14.0, 6.0), 0xFFD93B);
            blob(at(12.0, -12.0), 10.0, 0xFFD93B);
            tri(at(20.0, -13.0), at(31.0, -10.0), at(20.0, -6.0), 0xF28C28);
            disc(at(14.0, -15.0), 2.4, 0x1B0E06);
            draw_ellipse(p.x - 3.0 * dir, p.y + bob + 3.0, 9.0, 5.0, 0.0, col(0xF2B92A, 1.0));
        }
        Kind::Frog => {
            let bob = 2.0 * (time * 3.0).sin();
            let at = |x: f32, y: f32| p + vec2(x * dir, y + bob);
            draw_ellipse(p.x, p.y + bob + 4.0, 26.0, 7.0, 0.0, col(0x3F8F45, 1.0));
            draw_ellipse(p.x, p.y + bob, 19.0, 13.0, 0.0, col(INK, 1.0));
            draw_ellipse(p.x, p.y + bob, 17.0, 11.0, 0.0, col(0x6CC47A, 1.0));
            for side in [-1.0, 1.0] { blob(at(4.0 + side * 8.0, -11.0), 5.5, 0x6CC47A); disc(at(4.0 + side * 8.0, -11.5), 3.2, 0xFFFFFF); disc(at(5.0 + side * 8.0, -11.5), 1.7, 0x1B0E06); }
            line(at(2.0, 3.0), at(13.0, 2.0), 2.0, INK);
        }
        Kind::Butterfly => {
            let flap = (time * 11.0).sin().abs() * 0.75 + 0.25;
            for side in [-1.0, 1.0] {
                draw_ellipse(p.x + side * 13.0 * flap, p.y - 6.0, 13.0 * flap + 2.0, 13.0, 0.0, col(INK, 1.0));
                draw_ellipse(p.x + side * 13.0 * flap, p.y - 6.0, 11.0 * flap, 11.0, 0.0, col(0xFF9FCB, 1.0));
                draw_ellipse(p.x + side * 10.0 * flap, p.y + 7.0, 9.0 * flap + 2.0, 8.0, 0.0, col(INK, 1.0));
                draw_ellipse(p.x + side * 10.0 * flap, p.y + 7.0, 7.0 * flap, 6.0, 0.0, col(0xFFC857, 1.0));
                disc(vec2(p.x + side * 13.0 * flap, p.y - 7.0), 3.0 * flap, 0xFFFFFF);
            }
            draw_ellipse(p.x, p.y, 4.0, 13.0, 0.0, col(INK, 1.0));
            line(p - vec2(0.0, 11.0), p + vec2(-6.0, -20.0), 1.8, INK);
            line(p - vec2(0.0, 11.0), p + vec2(6.0, -20.0), 1.8, INK);
        }
    }
}

fn bubble(p: Vec2, r: f32, time: f32) {
    let r = r + 1.5 * (time * 4.0).sin();
    draw_circle(p.x, p.y, r, col(0xBFE9FF, 0.35));
    draw_circle_lines(p.x, p.y, r, 3.0, col(0xFFFFFF, 0.9));
    draw_circle_lines(p.x, p.y, r - 4.0, 1.5, col(0x8FD3F4, 0.8));
    draw_circle(p.x - r * 0.4, p.y - r * 0.4, r * 0.16, col(0xFFFFFF, 0.9));
}

fn key(p: Vec2, paint: u32) {
    line(p + vec2(-2.0, 0.0), p + vec2(17.0, 0.0), 8.0, INK);
    line(p + vec2(10.0, 0.0), p + vec2(10.0, 9.0), 7.0, INK);
    line(p + vec2(16.0, 0.0), p + vec2(16.0, 8.0), 7.0, INK);
    blob(p + vec2(-8.0, 0.0), 8.0, paint);
    line(p + vec2(-2.0, 0.0), p + vec2(16.0, 0.0), 4.0, paint);
    line(p + vec2(10.0, 0.0), p + vec2(10.0, 8.0), 3.0, paint);
    line(p + vec2(16.0, 0.0), p + vec2(16.0, 7.0), 3.0, paint);
    disc(p + vec2(-8.0, 0.0), 3.0, INK);
}

/// A platform that comes and goes: a sticky note, a bubble or a leaf.
fn blink(b: &Blink, t: f32, theme: Theme) {
    let (x, y, k) = (b.pos.x - b.width / 2.0, b.pos.y, b.clock(t));
    if !b.there(t) {
        // Where it will be again.
        for i in 0..(b.width / 12.0) as i32 { draw_rectangle(x + i as f32 * 12.0, y, 6.0, 2.5, col(INK, 0.3)); }
        return;
    }
    // It flickers before it goes.
    let left = Blink::STAYS - k;
    let a = if left < 0.7 && (t * 14.0) as i32 % 2 == 0 { 0.35 } else { (k * 6.0).min(1.0) };
    let (body, shine) = match theme { Theme::Desk => (0xFFE66B, 0xFFF6BF), Theme::Garden => (0x58B455, 0x8AD27F), _ => (0xBFE9FF, 0xFFFFFF) };
    draw_rectangle(x - 2.0, y - 2.0, b.width + 4.0, 15.0, col(INK, a));
    draw_rectangle(x, y, b.width, 11.0, col(body, a));
    draw_rectangle(x + 5.0, y + 2.0, b.width - 10.0, 2.5, col(shine, a));
    if theme == Theme::Bath || theme == Theme::Kitchen { for i in 0..(b.width / 24.0) as i32 { draw_circle_lines(x + 12.0 + i as f32 * 24.0, y + 6.0, 9.0, 2.0, col(0xFFFFFF, a)); } }
}

/// Steam in the bathroom, a sprinkler in the garden.
fn jet(j: &okruszek::level::Jet, t: f32, theme: Theme) {
    let p = j.pos;
    slab(p.x - 13.0, p.y - 8.0, 26.0, 8.0, 0x8D97A6);
    draw_rectangle(p.x - 6.0, p.y - 13.0, 12.0, 6.0, col(INK, 1.0));
    let paint = if theme == Theme::Garden { 0x6CC6F2 } else { 0xFFFFFF };
    if j.on(t) {
        let n = (j.height / 16.0) as i32;
        for i in 0..n {
            let u = i as f32 / n as f32;
            let wob = 5.0 * (t * 20.0 + i as f32 * 1.3).sin();
            draw_circle(p.x + wob * u, p.y - 14.0 - u * (j.height - 16.0), 10.0 + 6.0 * u + 2.0 * (t * 30.0 + i as f32).sin(), col(paint, 0.85 - 0.3 * u));
        }
        draw_circle_lines(p.x, p.y - j.height + 6.0, 15.0, 2.5, col(0x6C7686, 0.5));
    } else if j.warns(t) {
        let u = (j.clock(t) - (CYCLE - 0.7)) / 0.7;
        for i in 0..3 { draw_circle(p.x + (i as f32 - 1.0) * 6.0, p.y - 18.0 - u * 26.0 - i as f32 * 5.0, 4.0 + u * 3.0, col(paint, 0.8)); }
    }
}

/// The level and everything in it.
pub fn world(g: &Game, v: View, fx: &Fx, time: f32) {
    let l = &g.level;
    let t = g.time();
    v.set();
    backdrop(v, l.theme);
    for d in &l.drips {
        draw_rectangle(d.pos.x - 8.0, -40.0, 16.0, d.pos.y + 30.0, col(INK, 1.0));
        draw_rectangle(d.pos.x - 5.5, -40.0, 11.0, d.pos.y + 28.0, col(0xB8C2CE, 1.0));
        slab(d.pos.x - 10.0, d.pos.y - 12.0, 20.0, 9.0, 0x8D97A6);
        let drop = |p: Vec2, r: f32| { draw_circle(p.x, p.y, r + 1.5, col(0x1F6FA8, 1.0)); draw_circle(p.x, p.y, r, col(0x6CC6F2, 1.0)); };
        match d.drop(t) {
            Some(p) => { tri(p + vec2(-6.0, -3.0), p + vec2(6.0, -3.0), p + vec2(0.0, -17.0), 0x1F6FA8); drop(p, 7.0); }
            None => drop(d.pos + vec2(0.0, 2.0), 2.0 + 5.0 * d.swell(t)),
        }
    }
    anthill(l.exit, time);
    tiles(l, v, time, g.ant.keys);
    for b in &l.blinks { blink(b, t, l.theme); }
    for j in &l.jets { jet(j, t, l.theme); }
    for p in &l.platforms {
        let at = p.at(t);
        slab(at.x - p.width / 2.0, at.y, p.width, PLATFORM_THICK, 0xEBC98A);
        for k in 0..(p.width / 16.0) as i32 { disc(vec2(at.x - p.width / 2.0 + 8.0 + k as f32 * 16.0, at.y + 7.0), 2.0, 0xB98A4B); }
    }
    for (k, f) in l.flags.iter().enumerate() { flag(*f, g.flag.is_some_and(|now| now >= k), time); }
    for (k, c) in l.crumbs.iter().enumerate() { if g.crumbs[k] { crumb(*c, time, k); } }
    for (k, c) in l.berries.iter().enumerate() { if g.berries[k] { berry(*c + vec2(0.0, 3.0 * (time * 2.5 + k as f32).sin()), 14.0, true); } }
    for (k, c) in l.keys.iter().enumerate() {
        if g.ant.keys >> k & 1 == 0 { key(*c + vec2(0.0, 4.0 * (time * 3.0 + k as f32).sin()), [GOLD, 0x6CC6F2, 0xFF8FA5, 0x9BE38A][k % 4]); }
    }
    for (k, b) in l.bugs.iter().enumerate() {
        if g.ant.squashed >> k & 1 == 1 { continue; }
        let (p, dir) = b.at(t);
        if b.kind == Kind::Spider { let top = b.a.y.min(b.b.y) - T * 1.5; line(vec2(p.x, top), p, 2.0, 0x8C97A8); disc(vec2(p.x, top), 4.0, 0x8C97A8); }
        bug(b.kind, p, dir, time);
    }
    if g.bubble && g.state == State::Play {
        let p = g.bubble_at();
        bubble(p, 26.0, time);
        // An arrow pointing at the help.
        let tip = p - vec2(0.0, 38.0 + 5.0 * (time * 6.0).sin());
        tri(tip, tip + vec2(-11.0, -16.0), tip + vec2(11.0, -16.0), INK);
        tri(tip - vec2(0.0, 4.0), tip + vec2(-7.0, -14.0), tip + vec2(7.0, -14.0), GOLD);
    }
    match g.state {
        State::Poof(_) | State::Over(_) => {}
        State::Ride { .. } => { ant(&g.ant, time); bubble(g.ant.pos, 30.0, time); }
        State::Done(d) => {
            // Into the anthill.
            let k = (1.0 - d * 2.5).max(0.0);
            if k > 0.0 { ant_at(g.ant.pos.lerp(l.exit - vec2(0.0, HH), 1.0 - k), g.ant.facing, d * 400.0, true, Vec2::ZERO, time); }
        }
        State::Play => ant(&g.ant, time),
    }
    fx.draw();
    set_default_camera();
}

/// A dark panel in the middle of the screen; gives its top-left corner.
pub fn panel(w: f32, h: f32) -> Vec2 {
    let u = unit();
    let p = vec2(screen_width() / 2.0 - w * u / 2.0, screen_height() / 2.0 - h * u / 2.0);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), col(0x000000, 0.35));
    draw_rectangle(p.x - 5.0 * u, p.y - 5.0 * u, (w + 10.0) * u, (h + 10.0) * u, col(GOLD, 1.0));
    draw_rectangle(p.x, p.y, w * u, h * u, col(0x4A2E1A, 1.0));
    p
}

/// A life.
pub fn heart(p: Vec2, r: f32, full: bool) {
    let shape = |r: f32, c: Color| {
        draw_circle(p.x - r * 0.5, p.y - r * 0.3, r * 0.58, c);
        draw_circle(p.x + r * 0.5, p.y - r * 0.3, r * 0.58, c);
        draw_triangle(vec2(p.x - r * 1.02, p.y), vec2(p.x + r * 1.02, p.y), vec2(p.x, p.y + r), c);
    };
    shape(r * 1.2, col(INK, 1.0));
    shape(r, col(if full { 0xFF4D6D } else { 0x6B5B5B }, 1.0));
    if full { draw_circle(p.x - r * 0.55, p.y - r * 0.45, r * 0.18, col(0xFFFFFF, 0.9)); }
}

/// A crumb for the top of the screen.
pub fn crumb_icon(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r + 2.0 * unit(), col(INK, 1.0));
    draw_circle(p.x, p.y, r, col(0xF4C24F, 1.0));
    draw_circle(p.x - r * 0.3, p.y - r * 0.3, r * 0.32, col(0xFFE9A8, 1.0));
}

pub fn padlock(p: Vec2, s: f32) {
    draw_circle_lines(p.x, p.y - 10.0 * s, 9.0 * s, 4.0 * s, col(0xE9EEF5, 1.0));
    draw_rectangle(p.x - 14.0 * s, p.y - 8.0 * s, 28.0 * s, 22.0 * s, col(GOLD, 1.0));
    draw_circle(p.x, p.y + 2.0 * s, 3.5 * s, col(INK, 1.0));
}

pub fn tick(p: Vec2, s: f32) {
    draw_line(p.x - 9.0 * s, p.y, p.x - 2.0 * s, p.y + 8.0 * s, 5.0 * s, col(0x4CC265, 1.0));
    draw_line(p.x - 2.0 * s, p.y + 8.0 * s, p.x + 11.0 * s, p.y - 9.0 * s, 5.0 * s, col(0x4CC265, 1.0));
}
