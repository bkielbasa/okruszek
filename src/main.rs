#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Okruszek: the window, the screens and the keys.
mod audio;
mod draw;

use audio::Sfx;
use draw::{col, text, tr, Align, Fx, View, GOLD};
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use okruszek::level::{Level, T};
use okruszek::levels::rooms;
use okruszek::save::{self, Save};
use okruszek::sim::{Event, Game, Input, State, DT};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
enum Screen { Name, Map, Play, Paused }

struct App {
    font: Font,
    save: Save,
    path: Option<PathBuf>,
    levels: Vec<Rc<Level>>,
    /// Each room: its name, the number of its first level and how many it has.
    rooms: Vec<((&'static str, &'static str), usize, usize)>,
    game: Game,
    level: usize,
    cursor: usize,
    fx: Fx,
    look: Vec2,
    time: f32,
    spare: f32,
    /// Crumbs picked up in a row ring higher and higher.
    streak: (f32, u8),
}

impl App {
    fn keep(&self) {
        if let Some(Err(e)) = self.path.as_deref().map(|p| save::store(p, &self.save)) { eprintln!("Could not save the game: {e}"); }
    }

    /// The room the chosen level is in.
    fn room(&self) -> usize { self.rooms.iter().rposition(|r| r.1 <= self.cursor).unwrap_or(0) }

    fn begin(&mut self, k: usize) {
        self.level = k;
        self.game = Game::new(self.levels[k].clone());
        self.look = self.game.ant.pos;
        self.fx = Fx::default();
        self.spare = 0.0;
    }

    /// Moves the game on by the time the last frame took.
    fn advance(&mut self, dt: f32, input: Input) {
        self.spare += dt;
        while self.spare >= DT {
            self.spare -= DT;
            self.game.step(input);
            let events: Vec<Event> = self.game.events.drain(..).collect();
            for e in events { self.hear(e); }
        }
        self.fx.update(dt);
        let a = &self.game.ant;
        let want = a.pos + vec2(a.facing * 80.0, -30.0);
        self.look += (want - self.look) * (dt * 5.0).min(1.0);
    }

    fn hear(&mut self, e: Event) {
        let at = self.game.ant.pos;
        match e {
            Event::Jump => audio::play(Sfx::Jump, 0.5),
            Event::Land => { audio::play(Sfx::Land, 0.5); self.fx.burst(at + vec2(0.0, 14.0), 5, 60.0, 4.0, 0.3, 0xE7D3A8, false); }
            Event::Boing => audio::play(Sfx::Boing, 0.8),
            Event::Bump => audio::play(Sfx::Bump, 0.8),
            Event::Ouch(p) => { audio::play(Sfx::Ouch, 0.8); self.fx.burst(p, 18, 200.0, 7.0, 0.5, 0xFFFFFF, false); }
            Event::Splash(p) => { audio::play(Sfx::Splash, 0.8); self.fx.burst(p, 20, 260.0, 5.0, 0.7, 0x6CC6F2, true); }
            Event::Crumb(p) => {
                let up = if self.time - self.streak.0 < 0.7 { (self.streak.1 + 1).min(12) } else { 0 };
                self.streak = (self.time, up);
                audio::play_at(Sfx::Crumb, 0.5, up);
                self.fx.burst(p, 6, 110.0, 3.5, 0.35, 0xFFE9A8, false);
            }
            Event::Berry(p) => { audio::play(Sfx::Berry, 0.8); self.fx.burst(p, 20, 220.0, 5.0, 0.6, 0xFF6F86, false); self.fx.burst(p, 10, 150.0, 4.0, 0.6, 0x6CC47A, false); }
            Event::Squash(p) => { audio::play(Sfx::Pop, 0.9); self.fx.burst(p, 14, 190.0, 5.0, 0.4, 0xFFFFFF, false); }
            Event::Over => audio::play(Sfx::Ouch, 1.0),
            Event::Key(p) => { audio::play(Sfx::Flag, 0.8); self.fx.burst(p, 16, 200.0, 4.0, 0.5, GOLD, false); }
            Event::Flag(p) => { audio::play(Sfx::Flag, 0.7); self.fx.burst(p - vec2(-14.0, 60.0), 14, 180.0, 4.0, 0.5, 0x4CC265, false); }
            Event::Bubble => audio::play(Sfx::Bubble, 0.8),
            Event::Pop(p) => { audio::play(Sfx::Pop, 0.8); self.fx.burst(p, 14, 240.0, 4.0, 0.35, 0xBFE9FF, false); }
            Event::Done => {
                audio::play(Sfx::Done, 0.9);
                self.fx.burst(self.game.level.exit - vec2(0.0, 60.0), 40, 380.0, 5.0, 1.0, GOLD, true);
                self.save.record(self.level, self.game.crumbs_taken() as u32, self.game.berries_taken());
                self.keep();
            }
        }
    }

    fn draw_play(&self) {
        let g = &self.game;
        draw::world(g, View::follow(&g.level, self.look), &self.fx, self.time);
        let (u, w) = (draw::unit(), screen_width());
        draw::crumb_icon(vec2(44.0 * u, 44.0 * u), 17.0 * u);
        text(&self.font, &format!("{}/{}", g.crumbs_taken(), g.crumbs.len()), 76.0 * u, 58.0 * u, 40.0, WHITE, Align::Left);
        for (k, there) in g.berries.iter().enumerate() { draw::berry(vec2(w - (150.0 - k as f32 * 52.0) * u, 44.0 * u), 19.0 * u, !there); }
        for k in 0..okruszek::sim::LIVES { draw::heart(vec2(w / 2.0 + (k as f32 - 1.0) * 46.0 * u, 46.0 * u), 15.0 * u, k < g.lives); }
        if let State::Over(_) = g.state { text(&self.font, tr("TRY AGAIN!", "SPRÓBUJ JESZCZE RAZ!"), w / 2.0, 330.0 * u, 80.0, col(0xFFB3A8, 1.0), Align::Center); }
        if g.time() < 3.0 { text(&self.font, tr(g.level.name.0, g.level.name.1), w / 2.0, 150.0 * u, 64.0, col(GOLD, 1.0), Align::Center); }
        if self.level == 0 && g.time() < 9.0 && g.flag.is_none() && !g.bubble {
            text(&self.font, tr("ARROWS  WALK       SPACE  JUMP", "STRZAŁKI  CHODZENIE       SPACJA  SKOK"), w / 2.0, 690.0 * u, 34.0, WHITE, Align::Center);
        }
        if g.bubble && g.state == State::Play { text(&self.font, tr("JUMP INTO THE BUBBLE!", "WSKOCZ W BAŃKĘ!"), w / 2.0, 690.0 * u, 40.0, col(0xBFE9FF, 1.0), Align::Center); }
    }

    fn draw_done(&self) {
        let (g, u, w) = (&self.game, draw::unit(), screen_width());
        let p = draw::panel(620.0, 380.0);
        let cheer = if self.save.name.is_empty() { tr("WELL DONE!", "BRAWO!").to_string() } else { format!("{}, {}!", tr("WELL DONE", "BRAWO"), self.save.name) };
        text(&self.font, &cheer, w / 2.0, p.y + 86.0 * u, if cheer.chars().count() > 14 { 50.0 } else { 72.0 }, col(GOLD, 1.0), Align::Center);
        draw::crumb_icon(vec2(w / 2.0 - 90.0 * u, p.y + 150.0 * u), 20.0 * u);
        text(&self.font, &format!("{}/{}", g.crumbs_taken(), g.crumbs.len()), w / 2.0 - 54.0 * u, p.y + 166.0 * u, 48.0, WHITE, Align::Left);
        for (k, there) in g.berries.iter().enumerate() { draw::berry(vec2(w / 2.0 + (k as f32 - 1.0) * 86.0 * u, p.y + 240.0 * u), 30.0 * u, !there); }
        let last = self.level + 1 == self.levels.len();
        text(&self.font, if last { tr("ENTER  MAP", "ENTER  MAPA") } else { tr("ENTER  NEXT LEVEL", "ENTER  DALEJ") }, w / 2.0, p.y + 344.0 * u, 36.0, col(0x9BE38A, 1.0), Align::Center);
    }

    fn draw_paused(&self) {
        let (u, w) = (draw::unit(), screen_width());
        let p = draw::panel(620.0, 360.0);
        text(&self.font, tr("PAUSED", "PAUZA"), w / 2.0, p.y + 90.0 * u, 72.0, col(GOLD, 1.0), Align::Center);
        for (k, line) in [tr("ENTER  PLAY ON", "ENTER  GRAJ DALEJ"), tr("B  A BUBBLE TO HELP", "B  BAŃKA DO POMOCY"), tr("ESC  MAP", "ESC  MAPA")].into_iter().enumerate() {
            text(&self.font, line, w / 2.0, p.y + (170.0 + k as f32 * 60.0) * u, 38.0, WHITE, Align::Center);
        }
    }

    /// The map of the house: one square for each level.
    fn draw_map(&self) {
        let (u, w, f) = (draw::unit(), screen_width(), &self.font);
        // Behind it all, the chosen level drifts by.
        let l = &self.game.level;
        let span = (l.width() - 600.0 * w / screen_height()).max(1.0);
        let x = ((self.time * 50.0) % (2.0 * span) - span).abs();
        draw::world(&self.game, View::follow(l, vec2(x + 300.0 * w / screen_height(), 400.0)), &self.fx, self.time);
        draw_rectangle(0.0, 0.0, w, screen_height(), col(0x2A1A0E, 0.55));

        text(f, "OKRUSZEK", w / 2.0, 140.0 * u, 120.0, col(GOLD, 1.0), Align::Center);
        let room = self.room();
        let (name, first, count) = self.rooms[room];
        let arrows = |on: bool, s: &'static str| if on { s } else { "" };
        text(f, &format!("{}  {}  {}", arrows(room > 0, "<"), tr(name.0, name.1), arrows(room + 1 < self.rooms.len(), ">")), w / 2.0, 216.0 * u, 44.0, WHITE, Align::Center);
        let (n, size, gap) = (count as f32, 132.0 * u, 28.0 * u);
        let left = w / 2.0 - (n * size + (n - 1.0) * gap) / 2.0;
        let open = self.save.open();
        for (k, level) in self.levels.iter().enumerate().skip(first).take(count) {
            let chosen = k == self.cursor;
            let (x, y) = (left + (k - first) as f32 * (size + gap), 260.0 * u - if chosen { 8.0 * u * (self.time * 5.0).sin().abs() } else { 0.0 });
            let r = self.save.get(k);
            draw_rectangle(x - 6.0 * u, y - 6.0 * u, size + 12.0 * u, size + 12.0 * u, col(if chosen { GOLD } else { draw::INK }, 1.0));
            draw_rectangle(x, y, size, size, col(if k > open { 0x6B5B4D } else if r.done { 0x4F8F5B } else { 0xB97C42 }, 1.0));
            if k > open { draw::padlock(vec2(x + size / 2.0, y + size / 2.0), 1.6 * u); continue; }
            text(f, &format!("{}", k - first + 1), x + size / 2.0, y + 78.0 * u, 76.0, WHITE, Align::Center);
            for b in 0..3 { draw::berry(vec2(x + size / 2.0 + (b as f32 - 1.0) * 34.0 * u, y + 106.0 * u), 11.0 * u, r.berries >> b & 1 == 1); }
            if r.done { draw::tick(vec2(x + size - 16.0 * u, y + 18.0 * u), u); }
            let _ = level;
        }
        let (l, r) = (&self.levels[self.cursor], self.save.get(self.cursor));
        text(f, tr(l.name.0, l.name.1), w / 2.0, 470.0 * u, 48.0, col(GOLD, 1.0), Align::Center);
        if self.cursor <= open {
            draw::crumb_icon(vec2(w / 2.0 - 60.0 * u, 512.0 * u), 13.0 * u);
            text(f, &format!("{}/{}", r.crumbs, l.crumbs.len()), w / 2.0 - 36.0 * u, 524.0 * u, 34.0, WHITE, Align::Left);
            text(f, tr("ENTER  PLAY", "ENTER  GRAJ"), w / 2.0, 590.0 * u, 46.0, col(0x9BE38A, 1.0), Align::Center);
        } else {
            text(f, tr("FINISH THE LEVEL BEFORE IT FIRST", "NAJPIERW UKOŃCZ POPRZEDNI POZIOM"), w / 2.0, 590.0 * u, 34.0, col(0xFFB3A8, 1.0), Align::Center);
        }
        if !self.save.name.is_empty() { text(f, &format!("{} {}", tr("ANT:", "MRÓWKA:"), self.save.name), w / 2.0, 644.0 * u, 30.0, col(0x8FD3F4, 1.0), Align::Center); }
        text(f, tr("LEFT / RIGHT  LEVEL     UP / DOWN  ROOM     N  NAME     T  POLSKI     M  MUSIC     F  FULL SCREEN     ESC  QUIT", "LEWO / PRAWO  POZIOM     GÓRA / DÓŁ  POKÓJ     N  IMIĘ     T  ENGLISH     M  MUZYKA     F  PEŁNY EKRAN     ESC  WYJŚCIE"), w / 2.0, 696.0 * u, 22.0, WHITE, Align::Center);
    }

    fn draw_name(&self, name: &str) {
        let (u, w) = (draw::unit(), screen_width());
        self.draw_map();
        let p = draw::panel(700.0, 300.0);
        text(&self.font, tr("WHAT IS YOUR NAME?", "JAK MASZ NA IMIĘ?"), w / 2.0, p.y + 80.0 * u, 54.0, col(GOLD, 1.0), Align::Center);
        let cursor = if (self.time * 2.0) as i32 % 2 == 0 { "_" } else { " " };
        text(&self.font, &format!("{name}{cursor}"), w / 2.0, p.y + 170.0 * u, 64.0, WHITE, Align::Center);
        text(&self.font, tr("ENTER  READY", "ENTER  GOTOWE"), w / 2.0, p.y + 260.0 * u, 32.0, col(0x9BE38A, 1.0), Align::Center);
    }
}

fn window() -> Conf {
    Conf { window_title: "Okruszek".into(), window_width: 1280, window_height: 720, high_dpi: true, sample_count: 4, icon: None::<Icon>, ..Default::default() }
}

fn system_is_polish() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty()).is_some_and(|v| v.to_lowercase().starts_with("pl"))
}

#[macroquad::main(window)]
async fn main() {
    prevent_quit();
    let path = save::default_path();
    let saved = path.as_deref().map(save::load).unwrap_or_default();
    draw::set_polish(saved.polish.unwrap_or_else(system_is_polish));
    let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/PaytoneOne-Regular.ttf")).expect("built-in font");
    draw::prepare(&mut font);
    next_frame().await;

    let (mut levels, mut list): (Vec<Rc<Level>>, Vec<_>) = (vec![], vec![]);
    for room in rooms() {
        list.push((room.name, levels.len(), room.levels.len()));
        levels.extend(room.levels.into_iter().map(Rc::new));
    }
    let cursor = saved.open().min(levels.len() - 1);
    let mut app = App {
        font, path, rooms: list, game: Game::new(levels[cursor].clone()), levels, level: cursor, cursor,
        fx: Fx::default(), look: Vec2::ZERO, time: 0.0, spare: 0.0, streak: (0.0, 0), save: saved,
    };
    if let Ok(dir) = std::env::var("OKRUSZEK_SHOTS") { return screenshots(app, &dir).await; }
    if !audio::start() { eprintln!("No sound device found; playing without sound."); }

    let mut screen = if app.save.name.is_empty() { Screen::Name } else { Screen::Map };
    let mut name = app.save.name.clone();
    let mut fullscreen = false;
    while get_char_pressed().is_some() {}
    loop {
        use KeyCode::*;
        let dt = get_frame_time().min(0.1);
        app.time += dt;
        if is_quit_requested() { break; }
        let typing = screen == Screen::Name;
        let enter = is_key_pressed(Enter) || is_key_pressed(KpEnter);
        let escape = is_key_pressed(Escape);
        if is_key_pressed(M) && !typing { audio::toggle_music(); }
        if is_key_pressed(F11) || is_key_pressed(F) && !typing { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
        audio::song(if matches!(screen, Screen::Play | Screen::Paused) { 1 + app.room() % 2 } else { 0 });

        match screen {
            Screen::Name => {
                while let Some(c) = get_char_pressed() { save::type_char(&mut name, c); }
                if is_key_pressed(Backspace) { name.pop(); }
                app.game.step(Input::default());
                app.game.events.clear();
                app.draw_name(&name);
                if enter || escape {
                    if enter { app.save.name = name.trim_end().to_string(); app.keep(); }
                    name = app.save.name.clone();
                    audio::play(Sfx::Select, 0.5);
                    screen = Screen::Map;
                }
            }
            Screen::Map => {
                let before = app.cursor;
                if is_key_pressed(Left) || is_key_pressed(A) { app.cursor = app.cursor.saturating_sub(1); }
                if is_key_pressed(Right) || is_key_pressed(D) { app.cursor = (app.cursor + 1).min(app.levels.len() - 1); }
                let room = app.room();
                if (is_key_pressed(Down) || is_key_pressed(S)) && room + 1 < app.rooms.len() { app.cursor = app.rooms[room + 1].1; }
                if (is_key_pressed(Up) || is_key_pressed(W)) && room > 0 { app.cursor = app.rooms[room - 1].1; }
                if app.cursor != before {
                    audio::play(Sfx::Select, 0.5);
                    app.game = Game::new(app.levels[app.cursor].clone());
                }
                app.game.step(Input::default());
                app.game.events.clear();
                app.draw_map();
                if is_key_pressed(T) {
                    draw::set_polish(!draw::polish());
                    app.save.polish = Some(draw::polish());
                    app.keep();
                }
                if is_key_pressed(N) { while get_char_pressed().is_some() {} screen = Screen::Name; }
                if (enter || is_key_pressed(Space)) && app.cursor <= app.save.open() {
                    audio::play(Sfx::Select, 0.6);
                    app.begin(app.cursor);
                    screen = Screen::Play;
                } else if enter { audio::play(Sfx::Bump, 0.6); }
                if escape { break; }
            }
            Screen::Play => {
                let held = |keys: &[KeyCode]| keys.iter().any(|k| is_key_down(*k));
                let input = Input { dir: held(&[Right, D]) as i32 as f32 - held(&[Left, A]) as i32 as f32, jump: held(&[Space, Up, W, Z, X]) };
                app.advance(dt, input);
                app.draw_play();
                match app.game.state {
                    State::Done(t) if t > 1.2 => {
                        app.draw_done();
                        if enter || escape {
                            let next = app.level + 1;
                            app.cursor = next.min(app.levels.len() - 1);
                            if enter && next < app.levels.len() { app.begin(next); } else {
                                app.game = Game::new(app.levels[app.cursor].clone());
                                screen = Screen::Map;
                            }
                        }
                    }
                    State::Done(_) => {}
                    State::Over(_) => app.look = app.look.lerp(app.game.ant.pos, 0.0),
                    _ => if escape || is_key_pressed(P) { screen = Screen::Paused; }
                }
            }
            Screen::Paused => {
                app.draw_play();
                app.draw_paused();
                if is_key_pressed(B) { app.game.help(); screen = Screen::Play; }
                if enter || is_key_pressed(P) { screen = Screen::Play; }
                if escape {
                    app.cursor = app.level;
                    app.game = Game::new(app.levels[app.cursor].clone());
                    screen = Screen::Map;
                }
            }
        }
        next_frame().await;
    }
}

/// Development aid: saves pictures of every screen and of every level, played by the computer.
async fn screenshots(mut app: App, dir: &str) {
    use okruszek::solve::{explore, HOLD};
    let shot = |name: &str| get_screen_data().export_png(&format!("{dir}/{name}.png"));
    // Nothing here touches what the player has saved.
    app.path = None;
    app.save = Save { name: "ZOSIA".into(), polish: Some(true), levels: vec![] };
    app.save.record(0, 31, 0b101);
    app.cursor = 6;
    for k in 1..6 { app.save.record(k, 20, 0b010); }
    app.game = Game::new(app.levels[6].clone());
    app.time = 0.4;
    for (polish, tag) in [(false, "en"), (true, "pl")] {
        draw::set_polish(polish);
        app.draw_map();
        shot(&format!("map-{tag}"));
        next_frame().await;
    }
    app.draw_name("ZOS");
    shot("name");
    next_frame().await;
    for k in 0..app.levels.len() {
        app.begin(k);
        let l = app.levels[k].clone();
        for half in 0..3 {
            let size = vec2(l.width() / 3.0, l.width() / 3.0 * screen_height() / screen_width());
            draw::world(&app.game, View { mid: vec2(size.x * (half as f32 + 0.5), l.height() - size.y / 2.0), size }, &app.fx, 0.0);
            shot(&format!("level{k}-all{half}"));
            next_frame().await;
        }
        let way = explore(&l).way.expect("a way through");
        for (n, input) in way.iter().enumerate() {
            for _ in 0..HOLD { app.advance(DT, *input); }
            app.time += DT * HOLD as f32;
            if n % (way.len() / 4) == way.len() / 8 {
                app.draw_play();
                shot(&format!("level{k}-{}", n / (way.len() / 4)));
                next_frame().await;
            }
        }
        for _ in 0..180 { app.advance(DT, Input::default()); }
        app.draw_play();
        app.draw_done();
        shot(&format!("level{k}-done"));
        next_frame().await;
    }
    // Help after a few failures, and the pause.
    app.begin(0);
    app.game.help();
    for _ in 0..40 { app.advance(DT, Input::default()); }
    app.draw_play();
    shot("bubble");
    next_frame().await;
    for k in 0..200 { app.advance(DT, Input { dir: 1.0, jump: k < 60 }); if matches!(app.game.state, State::Ride { u, .. } if u > 0.4) { break; } }
    app.draw_play();
    shot("ride");
    next_frame().await;
    app.draw_play();
    app.draw_paused();
    shot("paused");
    next_frame().await;
    let _ = T;
}
