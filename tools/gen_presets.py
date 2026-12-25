#!/usr/bin/env python3
"""Writes the factory sounds: factory/bank-1.syx, factory/bank-2.syx (64 each) and factory/index.txt.

    cargo build --release --bin ikutaro-render && python3 tools/gen_presets.py target/release/ikutaro-render

Every sound is played by the engine itself, a chord and a single note, and its volume is set so that all of them are about
equally loud. The banks are ordinary exclusive messages in the technique's classic layout.
"""

import os
import re
import subprocess
import sys
import tempfile

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sounds  # noqa: E402

import bank_a  # noqa: E402, F401
import bank_b  # noqa: E402, F401

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FS = 32000
TARGET = -21.0  # loudness of a chord, in dB below full scale


def message(at, body):
    a = [at >> 14 & 127, at >> 7 & 127, at & 127]
    return bytes([0xF0, 0x41, 0, 0x14, 0x12, *a, *body, -(sum(a) + sum(body)) & 127, 0xF7])


def bank(patches, base=2 << 14):
    return b"".join(message(base + 448 * n + i, p[i : i + 64]) for n, p in enumerate(patches) for i in range(0, 448, 64))


def weigh(x):
    """Loudness: what the ear makes of it, by a gentle curve that forgives the bass."""
    n = 1 << 17
    X = np.fft.rfft(x, n, axis=0)
    f = np.fft.rfftfreq(n, 1 / FS)
    w = (f / 130) ** 2 / (1 + (f / 130) ** 2) * (1 + 0.6 * (f / 1800) ** 2 / (1 + (f / 1800) ** 2))
    return np.fft.irfft(X * w[:, None], n, axis=0)[: len(x)]


def loudness(x):
    y = weigh(x)
    n = FS * 2 // 5
    p = np.array([(y[i : i + n] ** 2).sum(1).mean() for i in range(0, len(y) - n, n // 4)])
    p = p[p > p.max() * 0.1]
    return 10 * np.log10(p.mean() + 1e-12)


def play(binary, patch, keys, hold, seconds, velocity=100):
    with tempfile.TemporaryDirectory() as d:
        open(d + "/s.syx", "wb").write(bank([patch], 0))
        with open(d + "/e", "w") as f:
            f.writelines(f"0 90 {k:02x} {velocity:02x}\n" for k in keys)
            f.writelines(f"{hold} 80 {k:02x} 00\n" for k in keys)
        subprocess.run([binary, "raw", d + "/s.syx", d + "/e", str(seconds), d + "/o"], check=True)
        return np.fromfile(d + "/o", "<f4").reshape(-1, 2)


def main():
    binary = sys.argv[1]
    listed, out, report = [], [], []
    for s in sounds.SOUNDS:
        mode = s["patch"]["mode"]
        chord = [36] if s["bass"] else [60] if mode == 5 else [36, 48, 55, 64, 67] if mode == 2 else [48, 55, 60, 64]
        # what comes in slowly is given the time to arrive
        hold = 5.0 if s["kind"] in ("Pads", "Motion", "Strings", "Icons") else 2.0
        vol = 100
        for _ in range(3):
            x = play(binary, sounds.bytes_of(s, vol), chord, hold, hold + 1.0)
            loud = loudness(x)
            want = TARGET - (3 if len(chord) == 1 else 0)
            new = int(np.clip(round(vol * 10 ** ((want - loud) / 20)), 20, 100))
            if abs(new - vol) < 2:
                break
            vol = new
        peak = 20 * np.log10(np.abs(x).max() + 1e-9)
        report.append((s["name"], vol, loud, peak))
        out.append(sounds.bytes_of(s, vol))
        listed.append(f"{s['kind']}|{s['name']}|{s['hint']}")
        assert re.fullmatch(r"[ -~]+", s["hint"]) and len(s["hint"]) <= 72, s["name"]
    assert len(out) == 128 and len(set(s["name"] for s in sounds.SOUNDS)) == 128
    os.makedirs(os.path.join(ROOT, "factory"), exist_ok=True)
    for i in range(2):
        open(os.path.join(ROOT, "factory", f"bank-{i + 1}.syx"), "wb").write(bank(out[64 * i : 64 * i + 64]))
    open(os.path.join(ROOT, "factory", "index.txt"), "w").write("\n".join(listed) + "\n")
    if "--report" in sys.argv:
        for name, vol, loud, peak in report:
            print(f"{name:20s} vol {vol:3d}  loudness {loud:6.1f}  peak {peak:6.1f}")


if __name__ == "__main__":
    main()
