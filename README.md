# Okruszek

A small platform game for young children. A little ant walks through the house, collects crumbs and finds its way to the anthill.
It is one program with nothing to install: no internet, no adverts, no purchases, no chat. Text is in Polish or English.

## Playing
| Key | What it does |
| --- | --- |
| Left / Right (or A / D) | Walk |
| Space (or Up, W, Z, X) | Jump; hold it longer to jump higher |
| Esc or P | Pause |
| Enter | Choose, go on |
| M | Music on or off |
| F or F11 | Full screen |
| Up / Down (on the map) | Another room |
| N, T (on the map) | Change the name, change the language |

- The ant has three lives in each level. Falling into water, touching spikes or steam, or walking into a hostile creature costs one
  and puts the ant back at the last flag. A strawberry gives a life back. With no lives left the level starts again.
- After two failed tries at the same stretch a soap bubble appears next to the flag. Jumping into it carries the ant to the next flag.
  The pause screen can call the bubble at once (B).
- Crumbs and the three hidden strawberries in each level are there for those who want them; a level is finished by reaching the anthill.
- Ladybirds, snails and spiders are hostile: jump on them to get rid of them. Ducks, frogs and butterflies are friends that throw
  the ant high when it lands on them.
- Sponges and mushrooms bounce, jam is sticky, soap is slippery, belts carry the ant along, fans blow upwards, vines can be climbed
  (hold jump), biscuits glide over the water, taps drip, steam and sprinklers go off every few seconds, sticky notes, bubbles and
  leaves come and go, and a key opens the gate of its colour.

Progress is saved by itself in `~/.local/share/okruszek` (Linux), `%APPDATA%\okruszek` (Windows) or
`~/Library/Application Support/okruszek` (macOS).

## Levels
Four rooms with five levels each: the kitchen, the desk, the bathroom and the garden. They are written in `src/levels.rs` with the small kit in `src/level.rs`.

## Building
`cargo run --release` (Rust is all that is needed). `cargo test` checks, by trying every possible way of playing, that each level can be
finished and that every crumb, strawberry, flag and helping bubble can be reached.
`OKRUSZEK_SHOTS=some/folder cargo run --release` saves pictures of every screen and level, played by the computer.

## Credits
Font: Paytone One (SIL Open Font License, see `assets`). Music: by cynicmusic, TinyWorlds, Cleyton Kauffman and Juhani Junkala, all
released as CC0 (public domain); the list is in `assets/music/CREDITS.txt`. Sound output: miniaudio (public domain or MIT-0). Everything else is drawn and
synthesised by the program.
