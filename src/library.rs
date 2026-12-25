//! The factory sounds, built in, and the ones in the player's own folder. Both are banks of exclusive messages; the
//! factory's come from `tools/gen_presets.py`.

use crate::dsp::patch::Patch;
use crate::sysex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BANKS: [&[u8]; 2] = [include_bytes!("../factory/bank-1.syx"), include_bytes!("../factory/bank-2.syx")];
const INDEX: &str = include_str!("../factory/index.txt");

pub struct Entry {
    pub patch: Patch,
    pub name: String,
    pub kind: String,
    pub hint: String,
}

/// The 128 sounds the plug-in brings along.
pub fn factory() -> &'static [Entry] {
    static LIST: OnceLock<Vec<Entry>> = OnceLock::new();
    LIST.get_or_init(|| {
        let patches = BANKS.iter().flat_map(|b| sysex::read(b));
        let lines = INDEX.lines().map(|l| {
            let mut f = l.splitn(3, '|').map(str::to_string);
            (f.next().unwrap_or_default(), f.next().unwrap_or_default(), f.next().unwrap_or_default())
        });
        patches.zip(lines).map(|(patch, (kind, name, hint))| Entry { patch, name, kind, hint }).collect()
    })
}

/// Where the player's banks live.
pub fn folder() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "APPDATA" } else { "HOME" }).map(PathBuf::from)?;
    Some(if cfg!(target_os = "macos") {
        home.join("Library/Audio/Presets/Jardim Sonoro/Ikutaro Synth")
    } else if cfg!(windows) {
        home.join("Jardim Sonoro/Ikutaro Synth")
    } else {
        home.join(".local/share/Jardim Sonoro/Ikutaro Synth")
    })
}

/// Every sound in every bank of a folder, bank by bank in the order of their names.
pub fn yours(folder: &Path) -> Vec<Entry> {
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(folder).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("syx"))).collect()).unwrap_or_default();
    files.sort();
    files.truncate(256);
    let mut out = Vec::new();
    for f in files {
        // no bank of this kind is larger than this
        if f.metadata().map_or(true, |m| m.len() > 1 << 20) {
            continue;
        }
        let Ok(data) = std::fs::read(&f) else { continue };
        let bank = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        for patch in sysex::read(&data) {
            let name = patch.name();
            out.push(Entry { kind: "Yours".into(), hint: bank.clone(), name: if name.is_empty() { "Unnamed".into() } else { name }, patch });
        }
        if out.len() > 4096 {
            break;
        }
    }
    out
}

/// Writes one sound under its own name. An older one of the same name gives way.
pub fn save(folder: &Path, patch: &Patch) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let name = patch.name();
    let path = folder.join(format!("{}.syx", if name.trim().is_empty() { "Unnamed" } else { name.trim() }));
    // whole or not at all
    let part = path.with_extension("part");
    std::fs::write(&part, sysex::write(patch))?;
    std::fs::rename(&part, &path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_factory_is_complete() {
        let f = factory();
        assert_eq!(f.len(), 128);
        let mut names = std::collections::HashSet::new();
        for e in f {
            assert_eq!(e.patch.name(), e.name);
            assert!(names.insert(&e.name), "{} twice", e.name);
            assert!(!e.kind.is_empty() && !e.hint.is_empty());
        }
    }

    #[test]
    fn a_saved_sound_comes_back() {
        let dir = std::env::temp_dir().join(format!("ikutaro-{}", std::process::id()));
        let mut p = factory()[3].patch.clone();
        p.set_name(crate::dsp::patch::PATCH, 18, "Mine 1");
        save(&dir, &p).unwrap();
        std::fs::write(dir.join("broken.syx"), [0xf0, 1, 2, 3]).unwrap();
        let back = yours(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(back.len(), 1);
        assert!(back[0].patch == p && back[0].hint == "Mine 1");
        assert!(yours(Path::new("/nowhere/at/all")).is_empty());
    }
}
