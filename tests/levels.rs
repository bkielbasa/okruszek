use okruszek::level::{Tile, ROWS, T};
use okruszek::levels::all;
use okruszek::level::{Build, Kind, Theme};
use okruszek::sim::{Event, Game, Input, State, HH, LIVES, TRIES};
use okruszek::solve::{explore, HOLD};
use std::rc::Rc;

#[test]
fn every_level_can_be_finished_and_everything_in_it_reached() {
    let from: usize = std::env::var("FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for (k, l) in all().into_iter().enumerate().skip(from) {
        let r = explore(&l);
        println!("{k} {}: {} states, way of {:?} keys, got as far as {:.1}", l.name.0, r.states, r.way.as_ref().map(|w| w.len()), r.far / T);
        assert_eq!(l.berries.len(), 3, "{}", l.name.0);
        assert!(l.at(l.start - 1.0) == Tile::Empty && l.at(l.start + 1.0).solid(), "{}: start", l.name.0);
        for (i, f) in l.flags.iter().enumerate() { assert!(r.near(*f - HH, 20.0), "{}: flag {i}", l.name.0); }
        for (i, c) in l.crumbs.iter().enumerate() { assert!(r.near(*c, 26.0), "{}: crumb {i} at {:?}", l.name.0, *c / T); }
        for (i, c) in l.keys.iter().enumerate() { assert!(r.near(*c, 26.0), "{}: key {i} at {:?}", l.name.0, *c / T); }
        for (i, c) in l.berries.iter().enumerate() { assert!(r.near(*c, 28.0), "{}: strawberry {i} at {:?}", l.name.0, *c / T); }
        let way = r.way.clone().unwrap_or_else(|| panic!("{}: no way to the end", l.name.0));

        // The way found works in the real game.
        let l = Rc::new(l);
        let mut g = Game::new(l.clone());
        for i in &way { for _ in 0..HOLD { g.step(*i); } }
        assert!(matches!(g.state, State::Done(_)), "{}: {:?} at {:?}", l.name.0, g.state, g.ant.pos / T);
        // A bubble has somewhere to wait at the start and at every flag.
        for f in [None].into_iter().chain((0..l.flags.len()).map(Some)) {
            g.flag = f;
            assert!(!l.at(g.bubble_at()).solid() && r.near(g.bubble_at(), 30.0), "{}: bubble after flag {f:?}", l.name.0);
        }
    }
}

#[test]
fn falling_in_sends_the_ant_back_and_a_bubble_helps_after_a_few_tries() {
    let l = Rc::new(all().remove(0));
    let mut g = Game::new(l.clone());
    g.ant = okruszek::sim::Ant::at(l.flags[0]);
    // Walk right without ever jumping: sooner or later there is water.
    let mut wet = 0;
    for _ in 0..200_000 {
        g.step(Input { dir: 1.0, jump: false });
        wet += g.events.drain(..).filter(|e| matches!(e, Event::Splash(_))).count() as u32;
        if wet == TRIES && g.state == State::Play { break; }
    }
    assert!(wet == TRIES && g.bubble && g.flag == Some(0), "{wet} {:?}", g.flag);
    assert!(g.ant.pos.distance(l.flags[0]) < 80.0);
    // Jumping on the spot reaches the bubble, which carries the ant to the next flag.
    let mut rode = false;
    for k in 0..2000 {
        let go = k > 60;
        g.step(Input { dir: if go { 1.0 } else { 0.0 }, jump: go && (k - 61) % 120 < 60 });
        rode |= matches!(g.state, State::Ride { .. });
        if rode && g.state == State::Play { break; }
    }
    assert!(rode && g.ant.pos.distance(l.flags[1]) < 60.0 && !g.bubble && g.fails == 0, "{:?} {:?}", g.state, g.ant.pos / T);
    assert!(g.ant.pos.y < ROWS as f32 * T);
}

#[test]
fn three_lives_and_hostile_creatures_go_when_jumped_on() {
    let l = Rc::new(Build::new(Theme::Kitchen, ("TEST", "TEST"), 40).ground(0, 40, 2).start(3, 2).bug(Kind::Snail, 8, 8, 2).berry(20, 2).exit(35, 2).done());
    // Walking into the snail costs a life each time, and the third starts the level again.
    let mut g = Game::new(l.clone());
    let (mut hurt, mut over) = (0, false);
    for _ in 0..6000 {
        g.step(Input { dir: 1.0, jump: false });
        hurt += g.events.iter().filter(|e| matches!(e, Event::Ouch(_))).count();
        over |= g.events.contains(&Event::Over);
        g.events.clear();
        if over && g.state == State::Play { break; }
    }
    assert!(hurt == LIVES as usize && over && g.lives == LIVES && g.ant.squashed == 0, "{hurt} {over} {}", g.lives);
    // Jumping on it gets rid of it, and a strawberry gives a life back.
    let mut g = Game::new(l.clone());
    g.lives = 1;
    let mut squashed = false;
    for k in 0..3000 {
        g.step(Input { dir: 1.0, jump: (30..80).contains(&k) });
        squashed |= g.events.iter().any(|e| matches!(e, Event::Squash(_)));
        g.events.clear();
        if matches!(g.state, State::Done(_)) { break; }
    }
    assert!(squashed && g.ant.squashed == 1 && g.lives == 2 && matches!(g.state, State::Done(_)), "{squashed} {} {:?} {:?}", g.lives, g.state, g.ant.pos / T);
}

#[test]
fn no_gate_can_be_passed_without_its_key() {
    for (n, l) in all().into_iter().enumerate() {
        for k in 0..l.keys.len() {
            let mut without = all().remove(n);
            without.keys[k] = okruszek::level::Level::nowhere();
            let r = explore(&without);
            println!("{} without key {k}: as far as {:.1}", l.name.0, r.far / T);
            assert!(r.way.is_none(), "{}: the end can be reached without key {k}", l.name.0);
        }
    }
}
