//! What is remembered between sessions: the name, the language and what was collected in each level.
use std::path::{Path, PathBuf};

pub const MAX_NAME: usize = 12;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Record { pub done: bool, pub crumbs: u32, /// One bit for each strawberry found.
    pub berries: u8 }

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Save { pub name: String, pub polish: Option<bool>, pub levels: Vec<Record> }

/// Adds a typed character if it can be part of a name.
pub fn type_char(name: &mut String, c: char) {
    if name.chars().count() < MAX_NAME && !(name.is_empty() && c == ' ') && (c.is_alphanumeric() || c == ' ' || c == '-') {
        let mut up = c.to_uppercase();
        if let (Some(u), None) = (up.next(), up.next()) { name.push(u); }
    }
}

impl Save {
    pub fn parse(text: &str) -> Save {
        let mut s = Save::default();
        for line in text.lines() {
            let mut w = line.split_whitespace();
            match w.next() {
                Some("name") => for c in line[4..].trim().chars() { type_char(&mut s.name, c); },
                Some("lang") => s.polish = w.next().map(|l| l == "PL"),
                Some("level") => {
                    let mut n = || w.next().and_then(|v| v.parse::<u32>().ok());
                    if let (Some(k), Some(crumbs), Some(berries)) = (n(), n(), n()) {
                        if k < 500 { s.record(k as usize, crumbs, (berries & 7) as u8); }
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let mut t = format!("name {}\n", self.name);
        if let Some(p) = self.polish { t += if p { "lang PL\n" } else { "lang EN\n" }; }
        for (k, r) in self.levels.iter().enumerate().filter(|(_, r)| r.done) { t += &format!("level {k} {} {}\n", r.crumbs, r.berries); }
        t
    }

    pub fn get(&self, k: usize) -> Record { self.levels.get(k).copied().unwrap_or_default() }

    /// Notes a finished level, keeping the best of every visit.
    pub fn record(&mut self, k: usize, crumbs: u32, berries: u8) {
        if self.levels.len() <= k { self.levels.resize(k + 1, Record::default()); }
        let r = &mut self.levels[k];
        *r = Record { done: true, crumbs: r.crumbs.max(crumbs), berries: r.berries | berries };
    }

    /// Levels up to and including this one may be played.
    pub fn open(&self) -> usize { self.levels.iter().take_while(|r| r.done).count() }
}

pub fn default_path() -> Option<PathBuf> {
    let full = |v: &str| std::env::var_os(v).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = if cfg!(windows) {
        full("APPDATA")?
    } else if cfg!(target_os = "macos") {
        full("HOME")?.join("Library/Application Support")
    } else {
        full("XDG_DATA_HOME").or_else(|| full("HOME").map(|h| h.join(".local/share")))?
    };
    Some(base.join("okruszek/save.txt"))
}

pub fn load(path: &Path) -> Save { std::fs::read_to_string(path).map(|t| Save::parse(&t)).unwrap_or_default() }

pub fn store(path: &Path, s: &Save) -> std::io::Result<()> {
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
    std::fs::write(path, s.text())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_saved_comes_back_and_only_gets_better() {
        let mut s = Save { name: "ZOSIA".into(), polish: Some(true), levels: vec![] };
        s.record(0, 20, 0b101);
        s.record(0, 12, 0b010);
        s.record(1, 3, 0);
        assert_eq!(s.get(0), Record { done: true, crumbs: 20, berries: 7 });
        assert_eq!(Save::parse(&s.text()), s);
        assert_eq!(s.open(), 2);
        assert_eq!(Save::parse("name  żółw <b>\nlevel x\nlevel 9999999 1 1\nrubbish").name, "ŻÓŁW B");
    }
}
