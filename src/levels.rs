//! The levels, room by room.
use crate::level::{Build, Kind::*, Level};

pub struct Room { pub name: (&'static str, &'static str), pub levels: Vec<Level> }

pub fn rooms() -> Vec<Room> {
    vec![Room { name: ("KITCHEN", "KUCHNIA"), levels: vec![first_steps(), sponges_and_jam(), drip_drop(), fans(), big_trip()] }]
}

/// Every level in order.
pub fn all() -> Vec<Level> { rooms().into_iter().flat_map(|r| r.levels).collect() }

fn first_steps() -> Level {
    Build::new(("FIRST STEPS", "PIERWSZE KROKI"), 112).ground(0, 112, 2).start(3, 2)
        .crumbs(7, 2, 5).block(15, 2, 2, 1).crumbs(15, 3, 2).crumbs(20, 2, 3)
        .block(25, 2, 3, 1).block(28, 2, 3, 2).crumbs(25, 3, 3).crumbs(28, 4, 3).berry(31, 6)
        .flag(36, 2)
        .water(41, 43).crumbs(41, 4, 2).crumbs(46, 2, 3)
        .shelf(51, 3, 4).crumbs(51, 4, 4).shelf(56, 4, 3).berry(57, 7)
        .flag(63, 2)
        .water(67, 69).water(72, 74).crumbs(69, 2, 3)
        .block(78, 2, 2, 2).crumbs(78, 4, 2)
        .bug(Ladybug, 83, 91, 2).crumbs(84, 2, 6)
        .shelf(95, 3, 3).shelf(99, 4, 3).crumbs(95, 4, 3).berry(100, 7)
        .exit(107, 2).done()
}

fn sponges_and_jam() -> Level {
    Build::new(("SPONGES AND JAM", "GĄBKI I DŻEM"), 124).ground(0, 124, 2).start(3, 2).crumbs(6, 2, 4)
        .sponge(12, 1).block(15, 2, 3, 3).crumbs(12, 4, 1).crumbs(12, 5, 1).crumbs(15, 5, 3).berry(17, 7).crumbs(20, 2, 3)
        .flag(24, 2)
        .jam(27, 1, 4).crumbs(27, 2, 4).water(34, 36).crumbs(34, 4, 2)
        .block(40, 2, 2, 1).sponge(44, 1).shelf(47, 5, 4).crumbs(47, 6, 4).shelf(52, 6, 3).berry(53, 9)
        .flag(60, 2)
        .water(64, 66).water(68, 70).crumbs(66, 2, 2)
        .jam(73, 1, 3).block(79, 2, 2, 2).thorns(81, 2, 2).crumbs(81, 5, 2)
        .bug(Snail, 86, 94, 2).crumbs(87, 2, 6)
        .sponge(97, 1).block(100, 2, 3, 4).crumbs(100, 6, 3).berry(96, 6).crumbs(105, 2, 4)
        .water(111, 113)
        .exit(118, 2).done()
}

fn drip_drop() -> Level {
    Build::new(("DRIP, DROP", "KAP, KAP"), 130).ground(0, 130, 2).start(3, 2).crumbs(6, 2, 3)
        .drip(11, 10, 2.4, 0.0).crumbs(13, 2, 2).drip(17, 10, 2.4, 1.2).block(21, 2, 2, 1)
        .flag(25, 2)
        .water(29, 36).plat(29, 1, 2, 5.0, 0.0, 4.0).crumbs(31, 3, 3)
        .crumbs(38, 2, 3).shelf(40, 3, 3).berry(41, 6)
        .water(44, 54).plat(44, 1, 2, 3.0, 0.0, 4.0).plat(52, 1, 2, -3.0, 0.0, 4.0).crumbs(48, 4, 2)
        .flag(57, 2)
        .drip(61, 10, 2.0, 0.0).drip(64, 10, 2.0, 0.7).drip(67, 10, 2.0, 1.4).crumbs(60, 2, 8)
        .block(71, 2, 2, 2)
        .plat(75, 1, 2, 0.0, 5.0, 4.0).block(78, 2, 4, 6).crumbs(78, 8, 4).berry(75, 9).shelf(83, 5, 2)
        .flag(87, 2)
        .water(91, 99).plat(91, 1, 2, 6.0, 0.0, 4.0)
        .bug(Ladybug, 101, 107, 2).crumbs(101, 2, 6)
        .water(110, 118).plat(110, 1, 2, 6.0, 2.0, 4.0).berry(114, 5).block(118, 2, 12, 2)
        .exit(125, 4).done()
}

fn fans() -> Level {
    Build::new(("FANS", "WIATRAKI"), 128).ground(0, 128, 2).start(3, 2).crumbs(6, 2, 3)
        .fan(11, 1).block(13, 2, 3, 5).crumbs(11, 3, 1).crumbs(11, 5, 1).crumbs(11, 7, 1).crumbs(13, 7, 3).berry(9, 8)
        .flag(19, 2)
        .thorns(23, 2, 2).crumbs(23, 4, 2).bug(Snail, 27, 33, 2)
        .water(37, 39).fan(39, 1).fan(40, 1).water(41, 43).shelf(43, 6, 4).crumbs(44, 7, 3).berry(46, 9).shelf(50, 4, 3)
        .flag(55, 2)
        .jam(58, 1, 3).thorns(63, 2, 1).crumbs(63, 4, 1)
        .flag(65, 2)
        .block(67, 2, 2, 2).block(69, 2, 2, 4).crumbs(69, 6, 2)
        .water(71, 79).plat(72, 5, 2, 4.0, 0.0, 4.0).block(79, 2, 3, 4).crumbs(79, 6, 3)
        .bug(Ladybug, 84, 90, 2).crumbs(84, 2, 6)
        .fan(93, 1).shelf(95, 6, 3).crumbs(93, 4, 1).crumbs(93, 6, 1).berry(99, 8)
        .flag(102, 2)
        .water(106, 108).water(110, 112).crumbs(108, 2, 2).thorns(115, 2, 2).crumbs(115, 4, 2)
        .exit(122, 2).done()
}

fn big_trip() -> Level {
    Build::new(("THE BIG TRIP", "WIELKA WYPRAWA"), 150).ground(0, 150, 2).start(3, 2).crumbs(6, 2, 4)
        .block(12, 2, 2, 1).block(14, 2, 2, 2).thorns(16, 2, 2).block(18, 2, 2, 2).crumbs(16, 6, 2)
        .bug(Snail, 22, 28, 2).crumbs(22, 2, 6)
        .flag(30, 2)
        .water(33, 41).plat(33, 1, 2, 6.0, 0.0, 4.0).crumbs(36, 3, 3)
        .sponge(43, 1).block(46, 2, 3, 4).crumbs(46, 6, 3).berry(42, 6)
        .thorns(49, 2, 9).plat(50, 5, 2, 5.0, 0.0, 4.0).block(58, 2, 3, 4)
        .flag(59, 6)
        .jam(63, 1, 3).water(68, 70)
        .fan(73, 1).block(75, 2, 2, 5).crumbs(73, 4, 1).crumbs(73, 6, 1).shelf(79, 6, 3).shelf(84, 5, 3).berry(85, 7)
        .flag(89, 2)
        .drip(92, 10, 2.0, 0.0).drip(95, 10, 2.0, 1.0).crumbs(91, 2, 6)
        .bug(Ladybug, 98, 104, 2)
        .water(107, 117).plat(107, 1, 2, 3.0, 0.0, 4.0).plat(115, 1, 2, -3.0, 0.0, 4.0).crumbs(111, 4, 2)
        .block(119, 2, 2, 2).sponge(122, 1).block(125, 2, 4, 4).crumbs(125, 6, 4)
        .plat(130, 5, 2, 0.0, 3.0, 4.0).berry(130, 11).block(133, 2, 17, 7).crumbs(134, 9, 6)
        .exit(144, 9).done()
}
