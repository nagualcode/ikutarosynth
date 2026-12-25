//! The wave memory: 262 144 words of our own at 32 kHz (`tools/grow_bank.py` grows it), and its directory. It is part of
//! the binary, so every instance reads the same pages and nothing is allocated for it.

pub const WORDS: usize = 262_144;

#[repr(C, align(64))]
struct Aligned<T: ?Sized>(T);
static BYTES: &Aligned<[u8; WORDS * 2]> = &Aligned(*include_bytes!("../../assets/waves.bin"));

#[cfg(not(target_endian = "little"))]
compile_error!("the wave memory is stored little-endian");

pub fn words() -> &'static [i16; WORDS] {
    // Aligned to 64 bytes, exactly the size, and every bit pattern is an i16.
    unsafe { &*(&raw const BYTES.0).cast::<[i16; WORDS]>() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wave {
    pub start: u32,
    /// A power of two: 2048 to 65536.
    pub len: u32,
    pub looped: bool,
}

const ATTACKS: [(&str, u32); 47] = [
    ("Marimba", 2),
    ("Vibes", 2),
    ("Xylo 1", 2),
    ("Xylo 2", 2),
    ("Log Bass", 4),
    ("Hammer", 1),
    ("Wood Drum", 1),
    ("Kalimba", 1),
    ("Pluck", 1),
    ("Chink", 1),
    ("Agogo", 1),
    ("Triangle", 2),
    ("Bells", 2),
    ("Nail File", 1),
    ("Pick", 1),
    ("Low Piano", 4),
    ("Mid Piano", 4),
    ("High Piano", 4),
    ("Harpsichord", 4),
    ("Harp", 2),
    ("Organ Click", 2),
    ("Steel Pluck", 2),
    ("Nylon Pluck", 2),
    ("E.Guitar 1", 2),
    ("E.Guitar 2", 2),
    ("Dirt", 2),
    ("Pick Bass", 2),
    ("Pop Bass", 2),
    ("Thump", 2),
    ("Upright", 2),
    ("Clarinet", 2),
    ("Breath", 2),
    ("Steam", 2),
    ("Flute High", 2),
    ("Flute Low", 2),
    ("Guiro", 1),
    ("Bamboo", 1),
    ("Harmonics", 2),
    ("Lips 1", 1),
    ("Lips 2", 1),
    ("Trumpet", 2),
    ("Trombones", 2),
    ("Contrabass", 2),
    ("Cello", 2),
    ("Violin Bow", 2),
    ("Violins", 2),
    ("Pizzicato", 2),
];
const LOOPS: [&str; 29] = [
    "Drawbars",
    "High Organ",
    "Low Organ",
    "E.Piano 1",
    "E.Piano 2",
    "Clavi",
    "Harpsi",
    "E.Bass 1",
    "A.Bass",
    "E.Bass 2",
    "E.Bass 3",
    "E.Guitar",
    "Cello Hold",
    "Violin Hold",
    "Reed",
    "Sax 1",
    "Sax 2",
    "Aah",
    "Ooh",
    "Male 1",
    "Spectrum 1",
    "Spectrum 2",
    "Spectrum 3",
    "Spectrum 4",
    "Spectrum 5",
    "Spectrum 6",
    "Spectrum 7",
    "Male 2",
    "Noise",
];
/// Windows over several waves at once, which is what makes them stutter: (name, start and length in pages of 2048 words).
const RUNS: [(&str, u32, u32); 24] = [
    ("Run 1", 98, 2),
    ("Run 2", 102, 2),
    ("Run 3 Bows", 104, 2),
    ("Run 4 Reeds", 106, 2),
    ("Run 5 Choir", 110, 2),
    ("Run 6 Glass", 118, 2),
    ("Run 7 Holds", 104, 8),
    ("Run 8 Prism", 112, 8),
    ("Run 9 Pianos", 24, 8),
    ("Run 10 Metal", 16, 8),
    ("Run 11 Steam", 64, 4),
    ("Run 12 Flutes", 68, 4),
    ("Run 13 Guiro", 72, 2),
    ("Run 14 Winds", 64, 8),
    ("Run 15 Lips", 76, 4),
    ("Run 16 Strings", 88, 8),
    ("Run 17 Organs", 92, 4),
    ("Run 18 Slap", 56, 4),
    ("Run 19 Skitter", 0, 16),
    ("Run 20 Section", 80, 16),
    ("Run 21 Shutter", 96, 16),
    ("Run 22 Plucks", 32, 32),
    ("Run 23 Machine", 64, 32),
    ("Run 24 Static", 96, 32),
];

const PAGE: u32 = 2048;

/// The hundred waves of the directory, by number less one.
pub fn wave(n: u8) -> Wave {
    let n = (n as usize).min(99);
    if n < 47 {
        let pages: u32 = ATTACKS[..n].iter().map(|a| a.1).sum();
        Wave { start: pages * PAGE, len: ATTACKS[n].1 * PAGE, looped: false }
    } else if n < 76 {
        let len = if n == 75 { 8 } else { 1 };
        Wave { start: (92 + n as u32 - 47) * PAGE, len: len * PAGE, looped: true }
    } else {
        let r = RUNS[n - 76];
        Wave { start: r.1 * PAGE, len: r.2 * PAGE, looped: true }
    }
}

pub fn name(n: u8) -> &'static str {
    match n {
        0..=46 => ATTACKS[n as usize].0,
        47..=75 => LOOPS[n as usize - 47],
        _ => RUNS[(n as usize - 76).min(23)].0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_covers_the_memory() {
        assert_eq!(wave(47).start, 188_416);
        assert_eq!(wave(75), Wave { start: 245_760, len: 16_384, looped: true });
        let mut names = std::collections::HashSet::new();
        for n in 0..100 {
            let w = wave(n);
            assert!(w.len.is_power_of_two() && (w.start + w.len) as usize <= WORDS, "wave {n}");
            assert!(!w.looped || w.start.is_multiple_of(w.len), "wave {n} is not aligned");
            assert!(names.insert(name(n)), "{} twice", name(n));
            let s = &words()[w.start as usize..(w.start + w.len) as usize];
            assert!(s.iter().any(|&v| v.unsigned_abs() > 12_000), "wave {n} is nearly silent");
        }
    }
}
