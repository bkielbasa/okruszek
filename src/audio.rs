//! The effects are made here from simple waves; the music is recorded and unpacked as it plays.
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

/// `playing` is the tune the decoder holds, `fade` how far it has faded in, `tune` room for its samples.
struct Mixer { voices: Vec<Voice>, seed: u32, music_on: bool, song: usize, playing: Option<usize>, fade: f32, tune: Vec<f32> }

static MIXER: Mutex<Mixer> = Mutex::new(Mixer { voices: Vec::new(), seed: 1, music_on: true, song: 0, playing: None, fade: 0.0, tune: Vec::new() });

extern "C" {
    fn okruszek_audio_start() -> i32;
    fn okruszek_music_open(data: *const u8, size: usize) -> i32;
    fn okruszek_music_read(out: *mut f32, frames: u32);
}

/// Called by the sound device for more stereo samples.
#[no_mangle]
extern "C" fn okruszek_mix(out: *mut f32, frames: u32) {
    let out = unsafe { std::slice::from_raw_parts_mut(out, frames as usize * 2) };
    if let Ok(mut m) = MIXER.lock() {
        let mut tune = std::mem::take(&mut m.tune);
        tune.clear();
        tune.resize(out.len(), 0.0);
        if m.music_on {
            if m.playing != Some(m.song) {
                let data = TRACKS[m.song].0;
                unsafe { okruszek_music_open(data.as_ptr(), data.len()); }
                (m.playing, m.fade) = (Some(m.song), 0.0);
            }
            unsafe { okruszek_music_read(tune.as_mut_ptr(), frames); }
        }
        let gain = TRACKS[m.song].1;
        for (f, t) in out.chunks_exact_mut(2).zip(tune.chunks_exact(2)) {
            let s = m.next();
            m.fade = (m.fade + 1.0 / (0.4 * RATE)).min(1.0);
            let vol = gain * m.fade;
            (f[0], f[1]) = (((s + t[0] * vol) * 1.1).tanh(), ((s + t[1] * vol) * 1.1).tanh());
        }
        m.tune = tune;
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
/// 0 for the map, then 1 for the first room, 2 for the second and so on.
pub fn song(k: usize) {
    let mut m = MIXER.lock().unwrap();
    m.song = if k == 0 { 0 } else { 1 + (k - 1) % (TRACKS.len() - 1) };
}

/// The tunes: the map, then one for each room.
/// Each with the loudness it is played at, so that all of them sound about as loud. Who wrote them: `assets/music/CREDITS.txt`.
const TRACKS: [(&[u8], f32); 5] = [
    (include_bytes!("../assets/music/map.mp3"), 0.282),
    (include_bytes!("../assets/music/kitchen.mp3"), 0.490),
    (include_bytes!("../assets/music/desk.mp3"), 0.490),
    (include_bytes!("../assets/music/bath.mp3"), 0.245),
    (include_bytes!("../assets/music/garden.mp3"), 0.229),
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

        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mix_never_clips_and_every_tune_unpacks() {
        for k in [Sfx::Done, Sfx::Berry, Sfx::Splash, Sfx::Boing, Sfx::Jump] { play(k, 1.0); }
        let mut out = vec![0.0f32; 2 * 44100 * 2];
        okruszek_mix(out.as_mut_ptr(), 44100 * 2);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() < 1.0) && out.iter().any(|s| s.abs() > 0.05));
        let _hold = MIXER.lock().unwrap();
        for (k, (data, gain)) in TRACKS.iter().enumerate() {
            assert!(unsafe { okruszek_music_open(data.as_ptr(), data.len()) } != 0, "tune {k}");
            let mut out = vec![0.0f32; 2 * 44100 * 20];
            unsafe { okruszek_music_read(out.as_mut_ptr(), 44100 * 20); }
            let rms = (out.iter().map(|s| s * s).sum::<f32>() / out.len() as f32).sqrt() * gain;
            assert!((0.03..0.12).contains(&rms), "tune {k} plays at {rms}");
        }
    }
}
