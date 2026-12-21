//! All sound is made here from simple waves: a few effects and two quiet tunes.
use std::sync::Mutex;

const RATE: f32 = 44100.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Sfx { Jump, Land, Boing, Bump, Ouch, Splash, Crumb, Berry, Flag, Bubble, Pop, Done, Select }

impl Sfx {
    fn length(self) -> f32 {
        match self { Sfx::Done => 1.5, Sfx::Berry | Sfx::Flag | Sfx::Bubble => 0.6, Sfx::Ouch | Sfx::Splash | Sfx::Boing => 0.4, Sfx::Jump | Sfx::Bump => 0.2, _ => 0.14 }
    }
}

struct Voice { kind: Sfx, gain: f32, t: f32, phase: f32, shift: f32 }

struct Mixer { voices: Vec<Voice>, seed: u32, music_on: bool, song: usize, beat: f32, lead: f32, bass: f32 }

static MIXER: Mutex<Mixer> = Mutex::new(Mixer { voices: Vec::new(), seed: 1, music_on: true, song: 0, beat: 0.0, lead: 0.0, bass: 0.0 });

extern "C" { fn okruszek_audio_start() -> i32; }

/// Called by the sound device for more stereo samples.
#[no_mangle]
extern "C" fn okruszek_mix(out: *mut f32, frames: u32) {
    let out = unsafe { std::slice::from_raw_parts_mut(out, frames as usize * 2) };
    if let Ok(mut m) = MIXER.lock() {
        for f in out.chunks_exact_mut(2) {
            let s = m.next();
            (f[0], f[1]) = (s, s);
        }
    }
}

/// The game plays on silently if there is no sound device.
pub fn start() -> bool { unsafe { okruszek_audio_start() != 0 } }
pub fn play(kind: Sfx, gain: f32) { play_at(kind, gain, 0); }
/// The same, so many semitones higher.
pub fn play_at(kind: Sfx, gain: f32, up: u8) {
    let mut m = MIXER.lock().unwrap();
    if m.voices.len() < 16 { m.voices.push(Voice { kind, gain, t: 0.0, phase: 0.0, shift: 2f32.powf(up as f32 / 12.0) }); }
}
pub fn toggle_music() { let mut m = MIXER.lock().unwrap(); m.music_on = !m.music_on; }
/// 0 for the map, 1 and 2 in the levels.
pub fn song(k: usize) {
    let mut m = MIXER.lock().unwrap();
    let k = k.min(SONGS.len() - 1);
    if m.song != k { (m.song, m.beat) = (k, 0.0); }
}

/// A tune: beats a minute, the melody in eighth notes as MIDI numbers (0 is a rest) and the bass note of each bar.
struct Song { bpm: f32, lead: [u8; 64], roots: [u8; 8] }

const SONGS: [Song; 3] = [
    // The map: calm, in F.
    Song { bpm: 104.0, roots: [53, 50, 46, 48, 53, 50, 46, 48], lead: [
        72, 0, 77, 0, 81, 0, 77, 0, 74, 0, 77, 0, 81, 77, 74, 0, 70, 0, 74, 0, 77, 0, 74, 0, 72, 0, 76, 0, 79, 76, 72, 0,
        81, 0, 84, 0, 81, 0, 77, 0, 77, 0, 81, 0, 77, 74, 0, 0, 74, 0, 77, 0, 82, 0, 77, 74, 76, 0, 79, 0, 84, 0, 0, 0,
    ] },
    // Walking along, in C.
    Song { bpm: 126.0, roots: [48, 45, 41, 43, 48, 45, 50, 43], lead: [
        76, 0, 79, 0, 84, 0, 79, 76, 72, 0, 76, 0, 81, 0, 76, 0, 77, 0, 81, 84, 81, 0, 77, 0, 79, 0, 83, 0, 86, 83, 79, 0,
        84, 0, 79, 76, 79, 0, 84, 0, 81, 0, 84, 88, 84, 0, 81, 0, 81, 0, 78, 81, 86, 0, 81, 0, 79, 83, 86, 0, 91, 0, 0, 0,
    ] },
    // A hop in the step, in G.
    Song { bpm: 132.0, roots: [43, 48, 50, 43, 40, 48, 50, 43], lead: [
        79, 83, 86, 0, 83, 0, 79, 0, 84, 0, 88, 84, 79, 0, 76, 0, 78, 81, 86, 0, 81, 0, 78, 0, 79, 0, 83, 0, 86, 0, 0, 0,
        88, 0, 83, 79, 83, 0, 88, 0, 84, 88, 91, 0, 88, 0, 84, 0, 86, 0, 81, 78, 81, 0, 86, 0, 83, 86, 91, 0, 79, 0, 0, 0,
    ] },
];

fn pitch(midi: u8) -> f32 { 440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0) }
fn square(p: f32, duty: f32) -> f32 { if p.fract() < duty { 1.0 } else { -1.0 } }
fn triangle(p: f32) -> f32 { 4.0 * (p.fract() - 0.5).abs() - 1.0 }

impl Mixer {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn next(&mut self) -> f32 {
        let dt = 1.0 / RATE;
        let mut s = 0.0;
        let mut voices = std::mem::take(&mut self.voices);
        for v in &mut voices {
            let len = v.kind.length();
            let (t, fade) = (v.t, 1.0 - v.t / len);
            let n = self.noise();
            let tune = |notes: &[u8], each: f32| pitch(notes[((t / each) as usize).min(notes.len() - 1)]);
            let freq = match v.kind {
                Sfx::Jump => 330.0 + 1500.0 * t, Sfx::Land => 130.0 - 300.0 * t, Sfx::Bump => 240.0 - 500.0 * t,
                Sfx::Boing => 220.0 + 500.0 * t + 60.0 * (t * 70.0).sin(),
                Sfx::Ouch => 500.0 - 700.0 * t + 40.0 * (t * 50.0).sin(),
                Sfx::Splash => 300.0 + 600.0 * t,
                Sfx::Crumb => 1046.0, Sfx::Select => 660.0, Sfx::Pop => 900.0 - 3000.0 * t,
                Sfx::Berry => tune(&[79, 84, 88, 91], 0.09),
                Sfx::Flag => tune(&[72, 76, 79], 0.12),
                Sfx::Bubble => 400.0 + 300.0 * (t * 9.0).sin().abs() + 500.0 * t,
                Sfx::Done => tune(&[72, 76, 79, 84, 79, 84, 88, 91], 0.14),
            } * v.shift;
            v.phase += freq * dt;
            let w = match v.kind {
                Sfx::Land | Sfx::Bump => triangle(v.phase) * 0.7 + n * 0.3 * fade,
                Sfx::Splash => n * 0.45 + triangle(v.phase) * 0.2,
                Sfx::Boing | Sfx::Ouch | Sfx::Bubble | Sfx::Jump | Sfx::Pop => triangle(v.phase) * 0.6,
                _ => square(v.phase, 0.5) * 0.3,
            };
            s += w * fade * fade.sqrt() * v.gain * 0.3;
            v.t += dt;
        }
        voices.retain(|v| v.t < v.kind.length());
        self.voices = voices;

        if self.music_on {
            let song = &SONGS[self.song];
            let eighth = 60.0 / song.bpm / 2.0;
            self.beat = (self.beat + dt / eighth) % 64.0;
            let i = self.beat as usize;
            let (f, sec) = (self.beat.fract(), self.beat.fract() * eighth);
            if song.lead[i] > 0 {
                self.lead = (self.lead + pitch(song.lead[i]) * dt) % 64.0;
                s += (triangle(self.lead) * 0.09 + square(self.lead, 0.5) * 0.012) * (1.0 - f * 0.7).min(f * 40.0);
            }
            let root = song.roots[i / 8] + if i % 4 == 2 { 7 } else { 0 };
            self.bass = (self.bass + pitch(root - 12) * dt) % 64.0;
            if i % 2 == 0 { s += triangle(self.bass) * 0.1 * (1.0 - f * 0.5).min(f * 60.0); }
            if i % 4 == 2 { s += self.noise() * 0.02 * (-sec * 40.0).exp(); }
        }
        (s * 1.1).tanh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunes_stay_in_range_and_the_mix_never_clips() {
        for s in &SONGS { assert!(s.lead.iter().all(|&n| n == 0 || (67..=96).contains(&n)) && s.roots.iter().all(|n| (36..=55).contains(n))); }
        for k in [Sfx::Done, Sfx::Berry, Sfx::Splash, Sfx::Boing, Sfx::Jump] { play(k, 1.0); }
        let mut out = vec![0.0f32; 2 * 44100 * 2];
        okruszek_mix(out.as_mut_ptr(), 44100 * 2);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() < 1.0) && out.iter().any(|s| s.abs() > 0.05));
    }
}
