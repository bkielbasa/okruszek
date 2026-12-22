//! The levels, room by room.
use crate::level::{Build, Kind::*, Level, Theme::*};

pub struct Room { pub name: (&'static str, &'static str), pub levels: Vec<Level> }

pub fn rooms() -> Vec<Room> {
    vec![
        Room { name: ("KITCHEN", "KUCHNIA"), levels: vec![first_steps(), sponges_and_jam(), drip_drop(), fans(), big_trip()] },
        Room { name: ("DESK", "BIURKO"), levels: vec![belts(), the_key(), sticky_notes(), spiders_and_pins(), desk_climb()] },
        Room { name: ("BATHROOM", "ŁAZIENKA"), levels: vec![slippery(), steam(), bubbles(), ducks(), big_wash()] },
        Room { name: ("GARDEN", "OGRÓD"), levels: vec![vines(), butterflies(), frogs_and_sprinklers(), high_in_the_grass(), way_home()] },
    ]
}

/// Every level in order.
pub fn all() -> Vec<Level> { rooms().into_iter().flat_map(|r| r.levels).collect() }

fn first_steps() -> Level {
    Build::new(Kitchen, ("FIRST STEPS", "PIERWSZE KROKI"), 112).ground(0, 112, 2).start(3, 2)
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
    Build::new(Kitchen, ("SPONGES AND JAM", "GĄBKI I DŻEM"), 124).ground(0, 124, 2).start(3, 2).crumbs(6, 2, 4)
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
    Build::new(Kitchen, ("DRIP, DROP", "KAP, KAP"), 130).ground(0, 130, 2).start(3, 2).crumbs(6, 2, 3)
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
    Build::new(Kitchen, ("FANS", "WIATRAKI"), 128).ground(0, 128, 2).start(3, 2).crumbs(6, 2, 3)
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
    Build::new(Kitchen, ("THE BIG TRIP", "WIELKA WYPRAWA"), 150).ground(0, 150, 2).start(3, 2).crumbs(6, 2, 4)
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

// The desk: belts, keys and gates, notes that come and go, spiders on threads. Water here is ink, thorns are pins and sponges are rubbers.

fn belts() -> Level {
    Build::new(Desk, ("THE BELT", "TAŚMA"), 118).ground(0, 118, 2).start(3, 2).crumbs(6, 2, 3)
        .belt(10, 1, 5, 1).crumbs(10, 2, 5).block(18, 2, 2, 1)
        .belt(23, 1, 5, -1).crumbs(23, 2, 5).berry(25, 4)
        .flag(31, 2)
        .water(35, 37).belt(37, 1, 4, 1).water(41, 43).crumbs(38, 2, 2)
        .block(46, 2, 2, 2).crumbs(46, 4, 2).thorns(48, 2, 2).block(50, 2, 2, 2).berry(49, 6)
        .flag(55, 2)
        .fly(Spider, 60, 2, 60, 6).crumbs(58, 2, 5)
        .shelf(65, 3, 3).crumbs(65, 4, 3).shelf(70, 4, 3).berry(71, 7)
        .belt(76, 1, 6, -1).crumbs(76, 2, 6)
        .flag(86, 2)
        .water(90, 98).plat(90, 1, 2, 6.0, 0.0, 4.0)
        .belt(100, 1, 4, 1).thorns(105, 2, 1).crumbs(105, 4, 1)
        .exit(112, 2).done()
}

fn the_key() -> Level {
    Build::new(Desk, ("KEYS", "KLUCZE"), 132).ground(0, 132, 2).start(3, 2)
        // The gate is in plain sight, its key up a stair that leads back the way the ant came.
        .shelf(16, 3, 3).shelf(11, 4, 3).shelf(6, 5, 3).crumbs(16, 4, 3).crumbs(11, 5, 3).key(7, 7).berry(8, 8).gate(22, 2, 12)
        .flag(25, 2)
        // A box with a gate of its own. The key to it hangs over the lid; the key to the way on lies inside, with a snail.
        .sponge(30, 1).block(33, 2, 1, 3).block(33, 5, 12, 1).blink(37, 6, 2, 0.0).key(38, 9).gate(44, 2, 3)
        .bug(Snail, 37, 42, 2).crumbs(38, 2, 4).berry(34, 3).key(35, 2).sponge(47, 1).gate(51, 2, 12)
        .flag(54, 2)
        // Against the belt, and the key is over the pin at its end.
        .belt(58, 1, 6, -1).crumbs(58, 2, 3).thorns(64, 2, 1).key(64, 4).gate(68, 2, 12)
        .flag(71, 2)
        .bug(Ladybug, 74, 80, 2).crumbs(74, 2, 6)
        .water(84, 92).plat(84, 1, 2, 6.0, 0.0, 4.0).key(88, 4).gate(94, 2, 12)
        .flag(97, 2)
        // Two gates, two keys: one high up, one where the spider goes up and down.
        .sponge(101, 1).shelf(103, 5, 3).crumbs(103, 6, 3).berry(104, 8).shelf(108, 6, 2).key(109, 8)
        .fly(Spider, 112, 2, 112, 6).key(112, 4).gate(116, 2, 12).gate(118, 2, 12).crumbs(120, 2, 3)
        .exit(126, 2).done()
}

fn sticky_notes() -> Level {
    Build::new(Desk, ("STICKY NOTES", "KARTECZKI"), 124).ground(0, 124, 2).start(3, 2).crumbs(6, 2, 3)
        .water(10, 16).blink(12, 1, 2, 0.0).crumbs(12, 3, 2)
        .flag(19, 2)
        .blink(23, 3, 2, 0.0).blink(26, 5, 2, 0.0).block(28, 2, 3, 6).crumbs(23, 4, 2).crumbs(26, 6, 2).crumbs(28, 8, 3).berry(29, 10).shelf(32, 5, 2)
        .fly(Spider, 36, 2, 36, 6)
        .flag(39, 2)
        .water(43, 53).blink(45, 1, 2, 0.0).blink(49, 1, 2, 3.0).crumbs(45, 3, 2).crumbs(49, 3, 2).berry(47, 4)
        .flag(56, 2)
        .belt(59, 1, 4, 1).fly(Spider, 65, 2, 65, 5).thorns(68, 2, 2).crumbs(68, 4, 2)
        .blink(73, 3, 2, 0.0).key(74, 6).gate(78, 2, 12)
        .flag(81, 2)
        .water(85, 95).plat(85, 1, 2, 3.0, 0.0, 4.0).blink(91, 1, 2, 0.0).berry(92, 4)
        .bug(Snail, 98, 104, 2).crumbs(98, 2, 6)
        .sponge(107, 1).block(110, 2, 3, 4).crumbs(110, 6, 3)
        .exit(118, 2).done()
}

fn spiders_and_pins() -> Level {
    Build::new(Desk, ("SPIDERS AND PINS", "PAJĄKI I PINEZKI"), 126).ground(0, 126, 2).start(3, 2).crumbs(6, 2, 3)
        .thorns(10, 2, 1).crumbs(10, 4, 1).thorns(14, 2, 1).crumbs(14, 4, 1).fly(Spider, 18, 2, 18, 6)
        .block(21, 2, 2, 2).block(23, 2, 4, 2).belt(23, 3, 4, 1).thorns(27, 2, 2).block(29, 2, 2, 2).crumbs(27, 6, 2)
        .flag(33, 2)
        .water(37, 39).fly(Spider, 41, 2, 41, 5).water(43, 45).crumbs(40, 2, 3)
        .sponge(48, 1).shelf(50, 5, 3).key(51, 6).berry(52, 8).gate(56, 2, 12)
        .flag(59, 2)
        .belt(62, 1, 5, -1).crumbs(62, 2, 5).fly(Spider, 69, 2, 69, 6)
        .block(72, 2, 2, 2).block(74, 2, 2, 4).flag(74, 6)
        .water(76, 84).blink(77, 5, 2, 0.0).blink(81, 5, 2, 3.0).block(84, 2, 3, 4).crumbs(77, 7, 2).crumbs(81, 7, 2).berry(80, 8)
        .flag(90, 2)
        .bug(Ladybug, 93, 99, 2).crumbs(93, 2, 6)
        .plat(104, 2, 2, 0.0, 4.0, 4.0).block(106, 2, 4, 5).crumbs(106, 7, 4).berry(104, 9)
        .exit(120, 2).done()
}

fn desk_climb() -> Level {
    Build::new(Desk, ("UP THE DESK", "BIURKOWA WSPINACZKA"), 140).ground(0, 140, 2).start(3, 2).crumbs(6, 2, 3)
        .belt(9, 1, 4, 1).water(13, 15).belt(15, 1, 4, 1).water(19, 21).crumbs(13, 4, 2).crumbs(19, 4, 2)
        .flag(24, 2)
        .fly(Spider, 28, 2, 28, 6).shelf(31, 3, 3).berry(32, 6).shelf(35, 4, 3).key(36, 5).gate(41, 2, 12)
        .flag(44, 2)
        .water(48, 60).plat(48, 1, 2, 3.0, 0.0, 4.0).blink(54, 1, 2, 0.0).blink(57, 1, 2, 3.0).crumbs(54, 3, 2).crumbs(57, 3, 2)
        .flag(63, 2)
        .sponge(66, 1).berry(65, 6).block(69, 2, 3, 4).belt(69, 5, 3, 1).thorns(72, 2, 8).plat(73, 5, 2, 4.0, 0.0, 4.0).block(80, 2, 3, 4)
        .flag(81, 6)
        .fly(Spider, 86, 2, 86, 6).bug(Snail, 89, 95, 2).crumbs(89, 2, 6)
        .blink(98, 3, 2, 0.0).blink(100, 5, 2, 0.0).shelf(102, 7, 3).key(103, 8).berry(104, 10).gate(108, 2, 12)
        .flag(111, 2)
        .water(115, 123).plat(115, 1, 2, 6.0, 0.0, 4.0)
        .block(125, 2, 2, 2).block(127, 2, 2, 4).block(129, 2, 11, 6).crumbs(129, 8, 5)
        .exit(135, 8).done()
}

// The bathroom: slippery soap, jets of steam, bubbles to stand on for a while, and ducks to bounce on.

fn slippery() -> Level {
    Build::new(Bath, ("SLIPPERY", "ŚLISKO"), 116).ground(0, 116, 2).start(3, 2).crumbs(6, 2, 3)
        .soap(10, 1, 6).crumbs(10, 2, 6).block(18, 2, 2, 1)
        .soap(22, 1, 4).water(26, 28).crumbs(26, 4, 2)
        .flag(31, 2)
        .water(35, 41).swim(Duck, 36, 39).crumbs(37, 4, 2).berry(38, 4)
        .soap(44, 1, 5).thorns(50, 2, 1).crumbs(50, 4, 1)
        .flag(54, 2)
        .shelf(58, 3, 3).block(62, 2, 4, 2).soap(62, 3, 4).crumbs(62, 4, 4).block(67, 2, 2, 3).berry(68, 7)
        .flag(72, 2)
        .water(76, 82).swim(Duck, 77, 80).crumbs(78, 4, 2)
        .bug(Snail, 85, 91, 2).crumbs(85, 2, 6)
        .soap(94, 1, 6).water(100, 102).shelf(104, 3, 3).berry(105, 6)
        .exit(110, 2).done()
}

fn steam() -> Level {
    Build::new(Bath, ("PUFF OF STEAM", "PARA BUCH"), 120).ground(0, 120, 2).start(3, 2).crumbs(6, 2, 3)
        .jet(11, 2, 4, 0.0).crumbs(13, 2, 2).jet(16, 2, 4, 2.0).block(20, 2, 2, 2)
        .flag(24, 2)
        .jet(28, 2, 4, 0.0).jet(31, 2, 4, 1.3).jet(34, 2, 4, 2.6).crumbs(29, 2, 2).crumbs(32, 2, 2).berry(36, 4)
        .water(38, 40).shelf(43, 3, 3).jet(44, 2, 5, 0.0).crumbs(43, 4, 3).shelf(48, 4, 3).berry(49, 7)
        .flag(54, 2)
        .soap(57, 1, 4).crumbs(57, 2, 4).jet(62, 2, 4, 0.0)
        .water(66, 72).swim(Duck, 67, 70)
        .flag(75, 2)
        .block(78, 2, 2, 2).block(80, 2, 6, 4).jet(82, 6, 3, 0.0).jet(84, 6, 3, 2.0).crumbs(81, 6, 1).crumbs(83, 6, 1).crumbs(85, 6, 1).berry(83, 8)
        .bug(Ladybug, 89, 95, 2).crumbs(89, 2, 6)
        .water(98, 106).plat(98, 1, 2, 6.0, 0.0, 4.0).jet(102, 1, 5, 1.0)
        .thorns(109, 2, 2).crumbs(109, 4, 2)
        .exit(114, 2).done()
}

fn bubbles() -> Level {
    Build::new(Bath, ("BUBBLES", "BĄBELKI"), 124).ground(0, 124, 2).start(3, 2).crumbs(6, 2, 3)
        .water(10, 20).blink(12, 1, 2, 0.0).blink(16, 1, 2, 3.0).crumbs(12, 3, 2).crumbs(16, 3, 2)
        .flag(23, 2)
        .blink(27, 3, 2, 0.0).blink(29, 5, 2, 0.0).blink(31, 7, 2, 0.0).shelf(34, 8, 3).berry(35, 11).crumbs(27, 4, 2).crumbs(29, 6, 2).crumbs(31, 8, 2)
        .shelf(39, 6, 2).shelf(43, 4, 2)
        .flag(47, 2)
        .water(51, 57).swim(Duck, 52, 55).soap(58, 1, 4).water(62, 68).swim(Duck, 63, 66).crumbs(53, 4, 2).crumbs(64, 4, 2)
        .flag(71, 2)
        .jet(75, 2, 4, 0.0).blink(78, 3, 2, 0.0).block(81, 2, 3, 4).jet(82, 6, 3, 2.0).crumbs(81, 6, 3).berry(84, 8)
        .flag(87, 2)
        .water(91, 103).plat(91, 1, 2, 3.0, 0.0, 4.0).blink(97, 1, 2, 3.0).blink(100, 1, 2, 2.0).berry(98, 4)
        .bug(Snail, 106, 112, 2).crumbs(106, 2, 6)
        .exit(118, 2).done()
}

fn ducks() -> Level {
    Build::new(Bath, ("DUCKS", "KACZKI"), 126).ground(0, 126, 2).start(3, 2).crumbs(6, 2, 3)
        .soap(9, 1, 4).water(13, 19).swim(Duck, 14, 17).soap(19, 1, 3).thorns(23, 2, 1).crumbs(23, 4, 1)
        .flag(27, 2)
        .water(31, 37).swim(Duck, 32, 35).crumbs(37, 2, 2).water(39, 45).swim(Duck, 40, 43).berry(42, 4)
        .flag(48, 2)
        .jet(52, 2, 4, 0.0).soap(54, 1, 4).crumbs(54, 2, 4).jet(59, 2, 4, 2.0)
        .sponge(63, 1).berry(62, 6).block(66, 2, 3, 4).crumbs(66, 6, 3).flag(67, 6)
        .water(69, 77).plat(70, 5, 2, 4.0, 0.0, 4.0).block(77, 2, 3, 4)
        .flag(82, 2)
        .blink(86, 3, 2, 0.0).blink(88, 5, 2, 0.0).shelf(91, 6, 3).key(92, 7).berry(93, 9).gate(97, 2, 12)
        .water(101, 107).swim(Duck, 102, 105)
        .soap(108, 1, 5).crumbs(108, 2, 5).thorns(114, 2, 1)
        .exit(120, 2).done()
}

fn big_wash() -> Level {
    Build::new(Bath, ("THE BIG WASH", "WIELKIE PRANIE"), 140).ground(0, 140, 2).start(3, 2).crumbs(6, 2, 3)
        .jet(10, 2, 4, 0.0).soap(12, 1, 5).crumbs(12, 2, 5).jet(18, 2, 4, 2.0)
        .water(21, 27).swim(Duck, 22, 25).berry(24, 4)
        .flag(30, 2)
        .fan(34, 1).block(36, 2, 3, 5).soap(36, 6, 3).crumbs(34, 4, 1).crumbs(34, 6, 1).crumbs(36, 7, 3)
        .water(39, 47).blink(40, 6, 2, 0.0).blink(44, 6, 2, 3.0).block(47, 2, 3, 5).berry(42, 9)
        .flag(48, 7)
        .bug(Ladybug, 52, 58, 2).crumbs(52, 2, 6)
        .water(61, 67).swim(Duck, 62, 65).key(64, 4).gate(70, 2, 12)
        .flag(73, 2)
        .soap(76, 1, 6).crumbs(76, 2, 3).jet(79, 2, 3, 0.0).water(82, 84)
        .sponge(87, 1).shelf(89, 5, 3).shelf(94, 6, 3).shelf(99, 7, 3).berry(100, 10).crumbs(89, 6, 3).crumbs(94, 7, 3)
        .flag(104, 2)
        .water(108, 118).plat(108, 1, 2, 3.0, 0.0, 4.0).blink(114, 1, 2, 3.0)
        .thorns(121, 2, 1)
        .block(124, 2, 2, 2).block(126, 2, 14, 4).jet(129, 6, 3, 0.0).jet(132, 6, 3, 2.0).crumbs(127, 6, 2).crumbs(130, 6, 2)
        .exit(136, 6).done()
}

// The garden: vines to climb, butterflies and frogs to bounce on, sprinklers, mushrooms (which are sponges) and leaves that come and go.

fn vines() -> Level {
    Build::new(Garden, ("VINES", "PNĄCZA"), 118).ground(0, 118, 2).start(3, 2).crumbs(6, 2, 3)
        .vine(11, 2, 6).block(12, 2, 3, 5).crumbs(11, 4, 1).crumbs(11, 6, 1).crumbs(12, 7, 3).berry(15, 9).crumbs(17, 2, 3)
        .flag(21, 2)
        .water(25, 27).sponge(29, 1).shelf(31, 5, 3).crumbs(31, 6, 3).vine(35, 6, 5).shelf(36, 9, 3).berry(37, 12)
        .flag(42, 2)
        .water(46, 52).fly(Butterfly, 46, 3, 52, 3).crumbs(48, 6, 2)
        .bug(Snail, 55, 61, 2).crumbs(55, 2, 6)
        .flag(64, 2)
        .thorns(68, 2, 2).crumbs(68, 4, 2).vine(73, 2, 5).block(74, 2, 2, 4).thorns(76, 2, 2).block(78, 2, 2, 4).crumbs(76, 8, 2)
        .flag(83, 2)
        .water(87, 93).swim(Frog, 88, 91).crumbs(89, 4, 2)
        .sponge(96, 1).berry(95, 6).block(99, 2, 3, 4).crumbs(99, 6, 3)
        .exit(112, 2).done()
}

fn butterflies() -> Level {
    Build::new(Garden, ("BUTTERFLIES", "MOTYLE"), 122).ground(0, 122, 2).start(3, 2).crumbs(6, 2, 3)
        .fly(Butterfly, 10, 3, 14, 3).berry(12, 6).block(18, 2, 2, 1)
        .water(22, 28).fly(Butterfly, 23, 3, 27, 3)
        .flag(31, 2)
        .vine(35, 2, 7).shelf(36, 7, 3).crumbs(35, 3, 1).crumbs(35, 5, 1).crumbs(35, 7, 1).crumbs(36, 8, 3)
        .fly(Butterfly, 40, 7, 43, 7).shelf(45, 8, 3).berry(46, 11).shelf(52, 6, 2).shelf(55, 4, 2)
        .flag(59, 2)
        .jet(63, 2, 4, 0.0).jet(66, 2, 4, 2.0).crumbs(64, 2, 2)
        .water(70, 76).swim(Frog, 71, 74)
        .bug(Ladybug, 79, 85, 2).crumbs(79, 2, 6)
        .flag(88, 2)
        .fly(Butterfly, 91, 4, 96, 4).sponge(99, 1).shelf(101, 5, 3).berry(102, 8)
        .thorns(109, 2, 2).crumbs(109, 4, 2)
        .exit(116, 2).done()
}

fn frogs_and_sprinklers() -> Level {
    Build::new(Garden, ("FROGS AND SPRINKLERS", "ŻABY I ZRASZACZE"), 124).ground(0, 124, 2).start(3, 2).crumbs(6, 2, 3)
        .water(10, 16).swim(Frog, 11, 14).jet(18, 2, 4, 0.0).water(21, 27).swim(Frog, 22, 25).crumbs(12, 4, 2).crumbs(23, 4, 2)
        .flag(30, 2)
        .vine(34, 2, 6).block(35, 2, 3, 5).jet(36, 7, 3, 0.0).crumbs(35, 7, 3)
        .thorns(38, 2, 4).vine(40, 5, 5).block(42, 2, 3, 5).berry(42, 9)
        .flag(43, 7)
        .bug(Snail, 47, 53, 2).crumbs(47, 2, 6)
        .flag(56, 2)
        .water(60, 72).swim(Frog, 61, 64).blink(66, 1, 2, 0.0).swim(Frog, 69, 71).berry(67, 4)
        .flag(75, 2)
        .jet(79, 2, 4, 0.0).jet(82, 2, 4, 1.3).jet(85, 2, 4, 2.6).crumbs(80, 2, 2).crumbs(83, 2, 2)
        .sponge(89, 1).shelf(91, 5, 3).crumbs(91, 6, 3).fly(Butterfly, 95, 6, 98, 6).shelf(100, 7, 3).berry(101, 10)
        .thorns(107, 2, 2)
        .exit(118, 2).done()
}

fn high_in_the_grass() -> Level {
    Build::new(Garden, ("HIGH IN THE GRASS", "WYSOKO W TRAWIE"), 128).ground(0, 128, 2).start(3, 2).crumbs(6, 2, 3)
        .vine(10, 2, 5).block(11, 2, 2, 4).vine(14, 5, 7).block(15, 2, 3, 9).crumbs(15, 11, 3).berry(17, 12)
        .crumbs(10, 3, 1).crumbs(10, 5, 1).crumbs(14, 7, 1).crumbs(14, 9, 1).shelf(19, 8, 2).shelf(22, 5, 2)
        .flag(26, 2)
        .water(30, 36).swim(Frog, 31, 34)
        .jet(38, 2, 4, 0.0).vine(41, 2, 6).block(42, 2, 3, 5).crumbs(42, 7, 3).flag(43, 7)
        .thorns(45, 2, 6).fly(Butterfly, 46, 6, 49, 6).berry(48, 9).block(51, 2, 3, 4)
        .flag(52, 6)
        .bug(Ladybug, 59, 65, 2).crumbs(59, 2, 6)
        .sponge(68, 1).vine(70, 6, 5).shelf(71, 9, 3).crumbs(71, 10, 3).berry(72, 12).shelf(75, 7, 2).shelf(78, 5, 2)
        .flag(82, 2)
        .water(86, 98).swim(Frog, 87, 90).blink(92, 1, 2, 0.0).swim(Frog, 95, 97)
        .flag(101, 2)
        .jet(105, 2, 4, 0.0).thorns(108, 2, 1).jet(111, 2, 4, 2.0).crumbs(106, 2, 2).crumbs(109, 4, 1)
        .vine(115, 2, 5).block(116, 2, 12, 4).crumbs(117, 6, 4)
        .exit(123, 6).done()
}

fn way_home() -> Level {
    Build::new(Garden, ("THE WAY HOME", "DROGA DO MROWISKA"), 150).ground(0, 150, 2).start(3, 2).crumbs(6, 2, 4)
        .bug(Snail, 10, 16, 2).water(19, 25).swim(Frog, 20, 23).crumbs(21, 4, 2).jet(27, 2, 4, 0.0)
        .flag(31, 2)
        .vine(35, 2, 6).block(36, 2, 3, 5).key(37, 7).berry(38, 9).gate(43, 2, 12)
        .flag(46, 2)
        .fan(50, 1).shelf(52, 6, 3).crumbs(50, 4, 1).crumbs(50, 6, 1).crumbs(52, 7, 3)
        .water(55, 61).fly(Butterfly, 56, 6, 59, 6).block(61, 2, 3, 4)
        .flag(62, 6)
        .water(69, 71).sponge(73, 1).berry(72, 6).block(76, 2, 3, 4).crumbs(76, 6, 3)
        .thorns(79, 2, 10).plat(80, 5, 2, 5.0, 0.0, 4.0).block(89, 2, 3, 4)
        .flag(90, 6)
        .jet(95, 2, 4, 0.0).jet(98, 2, 4, 2.0).bug(Ladybug, 101, 107, 2).crumbs(101, 2, 6)
        .flag(110, 2)
        .water(114, 126).swim(Frog, 115, 118).blink(120, 1, 2, 0.0).swim(Frog, 123, 125)
        .vine(130, 2, 8).block(131, 2, 19, 7).crumbs(132, 9, 6).berry(133, 11)
        .exit(144, 9).done()
}
