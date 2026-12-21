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
| N, T (on the map) | Change the name, change the language |

- Nothing is ever lost. Falling into water or onto spikes puts the ant back at the last flag, and flags are close together.
- After three failed tries at the same stretch a soap bubble appears next to the flag. Jumping into it carries the ant to the next flag.
  The pause screen can call the bubble at once (B).
- Crumbs and the three hidden strawberries in each level are there for those who want them; a level is finished by reaching the anthill.
- Ladybirds and snails only get in the way: walking into one gives a gentle push, jumping onto one bounces the ant up.
- Sponges bounce, jam is sticky, fans blow upwards, biscuits glide over the water and taps drip.

Progress is saved by itself in `~/.local/share/okruszek` (Linux), `%APPDATA%\okruszek` (Windows) or
`~/Library/Application Support/okruszek` (macOS).

## Levels
So far there is one room, the kitchen, with five levels. They are written in `src/levels.rs` with the small kit in `src/level.rs`.

## Building
`cargo run --release` (Rust is all that is needed). `cargo test` checks, by trying every possible way of playing, that each level can be
finished and that every crumb, strawberry, flag and helping bubble can be reached.
`OKRUSZEK_SHOTS=some/folder cargo run --release` saves pictures of every screen and level, played by the computer.

## Credits
Font: Paytone One (SIL Open Font License, see `assets`). Sound output: miniaudio (public domain or MIT-0). Everything else is drawn and
synthesised by the program.
