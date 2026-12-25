//! Sound banks as the exclusive messages of the technique's classic instruments: whole banks of 64 and single sounds,
//! in and out.

use crate::dsp::patch::{Patch, SIZE};

const HEAD: [u8; 2] = [0xf0, 0x41];
const MODEL: u8 = 0x14;
/// "Here is some data", in play and in the two transfer modes.
const DATA: [u8; 2] = [0x12, 0x42];
/// Where the bank of 64 sounds begins, and where the one in the hands does.
const BANK: usize = 2 << 14;
const PER_BANK: usize = 64;

/// The sounds a file holds, in order. A sound with a piece missing is left out.
pub fn read(data: &[u8]) -> Vec<Patch> {
    let mut hand = vec![None; SIZE];
    let mut bank = vec![None; SIZE * PER_BANK];
    let mut rest = data;
    while let Some(start) = rest.iter().position(|&b| b == HEAD[0]) {
        rest = &rest[start..];
        let end = rest[1..].iter().position(|&b| b & 0x80 != 0).map_or(rest.len(), |e| e + 1);
        let m = &rest[..end];
        rest = &rest[end..];
        // F0 41 device model command address address address data ... sum
        if m.len() < 10 || m[1] != HEAD[1] || m[3] != MODEL || !DATA.contains(&m[4]) {
            continue;
        }
        let at = (m[5] as usize) << 14 | (m[6] as usize) << 7 | m[7] as usize;
        let body = &m[8..m.len() - 1];
        for (i, &v) in body.iter().enumerate() {
            let at = at + i;
            if let Some(slot) = hand.get_mut(at) {
                *slot = Some(v);
            } else if at >= BANK
                && let Some(slot) = bank.get_mut(at - BANK)
            {
                *slot = Some(v);
            }
        }
    }
    let whole = |b: &[Option<u8>]| b.iter().copied().collect::<Option<Vec<u8>>>().and_then(|b| Patch::from_bytes(&b));
    bank.chunks(SIZE).chain([&hand[..]]).filter_map(whole).filter(|p| p.0[..64].iter().any(|v| *v != 0)).collect()
}

fn message(at: usize, body: &[u8], out: &mut Vec<u8>) {
    let address = [(at >> 14) as u8 & 0x7f, (at >> 7) as u8 & 0x7f, at as u8 & 0x7f];
    out.extend([HEAD[0], HEAD[1], 0, MODEL, DATA[0]]);
    out.extend(address);
    out.extend(body);
    let sum: u32 = address.iter().chain(body).map(|v| *v as u32).sum();
    out.extend([(sum as u8).wrapping_neg() & 0x7f, 0xf7]);
}

/// One sound, for the instrument's hands.
pub fn write(p: &Patch) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, block) in p.0.chunks(64).enumerate() {
        message(i * 64, block, &mut out);
    }
    out
}

/// Up to 64 sounds as a bank.
pub fn write_bank(sounds: &[Patch]) -> Vec<u8> {
    let mut out = Vec::new();
    for (n, p) in sounds.iter().take(PER_BANK).enumerate() {
        for (i, block) in p.0.chunks(64).enumerate() {
            message(BANK + n * SIZE + i * 64, block, &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_survive_the_trip() {
        let mut p = Patch::blank();
        p.set_name(384, 18, "There and back");
        assert!(read(&write(&p)) == [p.clone()]);
        let mut q = Patch::blank();
        q.set_name(384, 18, "The other one");
        let bank = write_bank(&[p.clone(), q.clone()]);
        assert!(read(&bank) == [p, q]);
    }

    #[test]
    fn rubbish_holds_no_sounds() {
        assert!(read(&[]).is_empty());
        assert!(read(&[0xf0; 400]).is_empty());
        assert!(read(b"RIFF....WAVE").is_empty());
        let mut cut = write(&Patch::blank());
        cut.truncate(300);
        assert!(read(&cut).is_empty());
    }
}
