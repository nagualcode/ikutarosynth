#!/usr/bin/env python3
"""Grows the wave memory of Ikutaro Synth (assets/waves.bin).

The memory holds 262 144 words at 32 kHz: 47 short attacks and 29 single-cycle loops, back to back. The combined
loops (77-100) are windows over the same words, which is why the order and the lengths matter.

Nothing in it comes from another synthesizer. The attacks are short cuts of the two public-domain (CC0) libraries of
Versilian Studios (VCSL and VSCO 2 CE), or recipes written here; the loops are harmonic recipes, some of them with the
harmonic amplitudes read off the same CC0 recordings. Every attack is then brought to a target loudness, spectral
balance and decay.

    python3 tools/grow_bank.py --vcsl DIR --vsco DIR [--cache DIR] [--report]

DIR are git clones (partial ones will do: files are read with `git show`).
"""
import argparse, hashlib, os, subprocess, warnings
import numpy as np
from scipy import signal
from scipy.io import wavfile

warnings.filterwarnings("ignore", category=wavfile.WavFileWarning)
FS = 32000
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OCT = (40, 80, 160, 315, 630, 1250, 2500, 5000, 10000, 15000)


# ---------------------------------------------------------------------------------------------- the free recordings

class Library:
    def __init__(self, dirs, cache):
        self.dirs, self.cache, self.names = dirs, cache, {}
        os.makedirs(cache, exist_ok=True)

    def files(self, lib):
        if lib not in self.names:
            out = subprocess.run(["git", "-C", self.dirs[lib], "ls-tree", "-r", "--name-only", "-z", "HEAD"], capture_output=True, check=True).stdout
            self.names[lib] = [n for n in out.decode("utf-8", "replace").split("\0") if n.lower().endswith(".wav")]
        return self.names[lib]

    def find(self, lib, key):
        """The one file whose path contains every word of `key` (separated by |)."""
        words = key.split("|")
        hit = [n for n in self.files(lib) if all(w in n for w in words)]
        if not hit:
            raise SystemExit(f"{lib}: nothing matches {key}")
        return sorted(hit, key=len)[0]

    def load(self, lib, key):
        name = self.find(lib, key)
        path = os.path.join(self.cache, hashlib.sha1(f"{lib}/{name}".encode()).hexdigest() + ".wav")
        if not os.path.exists(path):
            data = subprocess.run(["git", "-C", self.dirs[lib], "show", f"HEAD:{name}"], capture_output=True, check=True).stdout
            open(path, "wb").write(data)
        fs, x = wavfile.read(path)
        x = x.astype(np.float64)
        x = x.mean(1) if x.ndim == 2 else x
        return fs, x / (np.abs(x).max() + 1e-9), name


# ---------------------------------------------------------------------------------------------- small tools

def onset(x, fs, db=-32.0):
    """First moment at which the 1 ms level comes within `db` of the maximum."""
    n = max(1, int(fs * 0.001))
    e = np.sqrt(np.convolve(x**2, np.ones(n) / n, "same"))
    return int(np.argmax(e > e.max() * 10 ** (db / 20)))


def pitch_of(x, fs, near):
    """The fundamental close to `near`, from the harmonics' common divisor."""
    i = onset(x, fs)
    s = x[i + int(0.03 * fs):i + int(0.03 * fs) + int(0.45 * fs)]
    n = 1 << 18
    X = np.abs(np.fft.rfft(s * np.hanning(len(s)), n))
    f = np.geomspace(near / 1.13, near * 1.13, 1200)
    score = np.zeros(len(f))
    for h in range(1, 7):
        score += np.interp(f * h, np.arange(len(X)) * fs / n, X) / h**0.3
    return float(f[np.argmax(score)])


def drift(y, root):
    """How far a short cut lies from the pitch it should have, as a ratio."""
    n = 1 << 18
    X = np.abs(np.fft.rfft(y * np.hanning(len(y)), n))
    f = root * np.geomspace(0.915, 1.093, 1601)
    score = sum(np.interp(f * h, np.arange(len(X)) * FS / n, X) / h**0.3 for h in range(1, 6))
    return float(f[np.argmax(score)] / root)


def resample(x, ratio):
    """Reads x at `ratio` input samples per output sample, band-limited."""
    n = int(len(x) / ratio)
    if ratio > 1:
        x = signal.sosfiltfilt(signal.butter(8, min(0.98, 0.94 / ratio), output="sos"), x)
    t = np.arange(n) * ratio
    k = np.arange(-15, 17)
    i = np.floor(t).astype(int)
    fr = t - i
    pad = np.pad(x, (16, 34))
    w = np.sinc(k[None, :] - fr[:, None]) * np.cos(np.pi / 2 * np.clip((k[None, :] - fr[:, None]) / 16.5, -1, 1)) ** 2
    return (pad[(i + 16)[:, None] + k[None, :]] * w).sum(1)


def bands(x):
    X = np.abs(np.fft.rfft(x, 16384)) ** 2
    f = np.fft.rfftfreq(16384, 1 / FS)
    e = np.array([X[(f >= a) & (f < b)].sum() for a, b in zip(OCT[:-1], OCT[1:])])
    return 10 * np.log10(e / e.sum() + 1e-9)


def balance(x, want, limit=20.0, rounds=6, floor=-46.0):
    """Tilts x with a smooth zero-phase filter until its octave bands meet `want` (dB of the total)."""
    want = np.array(want, float)
    mid = np.sqrt(np.array(OCT[:-1], float) * np.array(OCT[1:]))
    gain = np.zeros(len(mid))
    y = x
    for _ in range(rounds):
        d = np.where((want > floor) | (bands(y) > floor), want - bands(y), 0)
        gain = np.clip(gain + 0.7 * d, -36, limit)
        f = np.fft.rfftfreq(2 * len(x), 1 / FS)
        g = np.interp(np.log2(np.maximum(f, 20)), np.log2(mid), gain)
        g = signal.savgol_filter(g, 101, 2)
        y = np.fft.irfft(np.fft.rfft(x, 2 * len(x)) * 10 ** (g / 20))[:len(x)]
    return y


def envelope(x, want, limit=16.0):
    """Bends the decay of x towards eight level targets (dB of the loudest eighth)."""
    n = len(x)
    for _ in range(4):
        have = np.array([10 * np.log10((q**2).mean() + 1e-12) for q in np.array_split(x, 8)])
        have -= have.max()
        d = np.clip(np.array(want, float) - have, -limit, limit)
        t = (np.arange(8) + 0.5) * n / 8
        x = x * 10 ** (np.interp(np.arange(n), t, d) / 20)
    return x


def fade(x, n_in=0, n_out=400):
    y = x.copy()
    if n_in:
        y[:n_in] *= np.sin(np.linspace(0, np.pi / 2, n_in)) ** 2
    y[-n_out:] *= np.cos(np.linspace(0, np.pi / 2, n_out)) ** 2
    return y


def level(x, peak=-2.0):
    return x / np.abs(x).max() * 10 ** (peak / 20)


def rng(seed):
    return np.random.default_rng(seed)


def noise(n, seed, lo=None, hi=None, order=2):
    x = rng(seed).standard_normal(n + 2048)
    if lo:
        x = signal.sosfilt(signal.butter(order, lo / (FS / 2), "highpass", output="sos"), x)
    if hi and hi < FS / 2:
        x = signal.sosfilt(signal.butter(order, hi / (FS / 2), "lowpass", output="sos"), x)
    x = x[2048:]
    return x / np.sqrt((x**2).mean())


def modes(n, table, seed=1, start=0.0):
    """Sum of damped partials: (Hz, amplitude, time to -60 dB in s)."""
    t = np.arange(n) / FS
    ph = rng(seed).uniform(-0.6, 0.6, len(table))
    y = np.zeros(n)
    for (f, a, t60), p in zip(table, ph):
        if f < 15000:
            y += a * np.sin(2 * np.pi * f * t + p + start) * 10 ** (-3 * t / t60)
    return y


def string(n, f0, pick=0.13, pickup=0.0, bright=2600.0, t60=2.4, damp=0.16, stiff=6e-5, count=90, seed=3, tone=1.0):
    """A plucked string, partial by partial: comb of the plucking point and of the pickup, losses that grow with frequency."""
    table = []
    for h in range(1, count):
        f = f0 * h * np.sqrt(1 + stiff * h * h)
        if f > 14500:
            break
        a = np.sin(np.pi * h * pick) / h**tone
        if pickup:
            a *= np.sin(np.pi * h * pickup)
        a /= np.sqrt(1 + (f / bright) ** 2)
        table.append((f, a, t60 / (1 + damp * h + (f / 3500) ** 2)))
    return modes(n, table, seed)


def click(n, seed, lo, hi, ms):
    return noise(n, seed, lo, hi) * np.exp(-np.arange(n) / (FS * ms / 1000))


def cut(lib, key, near, root, n, L, pre=0.0015, skip=0.0, keep_pitch=False):
    """A short attack out of a recording: tuned so that its fundamental `near` lands on `root`."""
    fs, x, name = L.load(lib, key)
    if keep_pitch:
        ratio = fs / FS * (1.0 if near is None else root / near)
        f0 = near or 0.0
    else:
        f0 = pitch_of(x, fs, near)
        ratio = root / f0 * fs / FS
    i = max(0, onset(x, fs, -34) + int((skip - pre) * fs))
    for _ in range(3):  # the first moments of a note are rarely at the pitch it settles on
        seg = x[i:i + int((n + 800) * ratio) + 2000]
        y = resample(seg, ratio)
        y = np.pad(y, (0, max(0, n - len(y))))[:n]
        if keep_pitch:
            break
        ratio /= drift(y, root)
    y = signal.sosfilt(signal.butter(1, 25 / (FS / 2), "highpass", output="sos"), y)
    L.log.append((key, name, f0))
    return y


def harmonics_of(lib, key, near, L, count=60, at=0.4, dur=0.8):
    """Mean amplitude of each harmonic of a held note."""
    fs, x, name = L.load(lib, key)
    i = onset(x, fs)
    f0 = pitch_of(x[i + int(at * fs):], fs, near)
    s = x[i + int(at * fs):i + int((at + dur) * fs)]
    n = 1 << 18
    X = np.abs(np.fft.rfft(s * np.blackman(len(s)), n))
    a = []
    for h in range(1, count + 1):
        c = f0 * h * n / fs
        if c * 1.02 + 3 >= len(X):
            break
        w = max(3, int(c * 0.008))
        a.append(np.sqrt((X[int(c) - w:int(c) + w + 1] ** 2).sum()))
    a = np.array(a)
    L.log.append((key, name, f0))
    return a / a.max()


def cycle(period, amps, seed=5, slot=2048, limit=14500, crest=True):
    """One cycle of `period` words from harmonic amplitudes, repeated over the slot."""
    amps = np.array(amps, float)
    k = np.arange(1, len(amps) + 1)
    ok = (k < period // 2) & (k * FS / period < limit)
    best = None
    for s in range(24 if crest else 1):
        ph = rng(seed + 997 * s).uniform(0, 2 * np.pi, len(amps))
        spec = np.zeros(period // 2 + 1, complex)
        spec[k[ok]] = amps[ok] * np.exp(1j * ph[ok])
        y = np.fft.irfft(spec, period)
        c = np.abs(y).max() / np.sqrt((y**2).mean())
        if best is None or c < best[0]:
            best = (c, y)
    return np.tile(best[1], slot // period)


def tilt(n, slope, comb=0.0, start=1):
    h = np.arange(1, n + 1, dtype=float)
    a = h ** (-slope)
    if comb:
        a *= np.abs(np.sin(np.pi * h * comb)) + 0.03
    a[:start - 1] = 0
    return a


def vowel(period, formants, slope=1.0, breath=0.0):
    f0 = FS / period
    h = np.arange(1, period // 2)
    f = h * f0
    a = np.zeros(len(h))
    for fc, bw, g in formants:
        a += 10 ** (g / 20) / np.sqrt(1 + ((f - fc) / (bw / 2)) ** 2)
    return a / h ** (slope - 0.0) * (1 + breath * (f > 2500))


def spectrum(lines, seed, slot=2048):
    """An inharmonic loop: clusters of neighbouring bins of the slot. lines: (Hz, amplitude, width in bins)."""
    spec = np.zeros(slot // 2 + 1, complex)
    r = rng(seed)
    for f, a, w in lines:
        c = f * slot / FS
        for b in range(int(c - w), int(c + w) + 2):
            d = (b - c) / max(w, 0.7)
            if 0 < b < slot // 2 and abs(d) <= 1.05:
                spec[b] += a * (1 - 0.55 * d * d) * r.uniform(0.55, 1.0) * np.exp(2j * np.pi * r.uniform())
    return np.fft.irfft(spec, slot)


# ---------------------------------------------------------------------------------------------- the forty-seven attacks
# name, words, how it is made, octave bands wanted (dB of total, 40 Hz up), decay wanted (dB per eighth)

V, C = "vcsl", "vsco"
IDIO, CH, AE, ME = "Idiophones/Struck Idiophones/", "Chordophones/", "Aerophones/", "Membranophones/"


def attacks(L):
    def mix(*p):
        n = max(len(a) for a in p)
        return sum(np.pad(a, (0, n - len(a))) for a in p)

    def org(n):
        t = np.arange(n) / FS
        y = sum(a * np.sin(2 * np.pi * f * t) for f, a in ((500, 1.0), (750, 0.9), (1000, 0.8), (1500, 1.0)))
        return y * 10 ** (-3 * t / 0.42) + 0.5 * click(n, 21, 900, 6000, 1.5)

    def dirt(n):
        s = string(n, 93.75, 0.11, 0.17, 3000, 3.0, seed=8) + 0.8 * string(n, 140.6, 0.11, 0.17, 3000, 3.0, seed=9) + 0.7 * string(n, 187.5, 0.11, 0.17, 3000, 3.0, seed=10)
        s = s / np.abs(s).max() * 14
        y = np.tanh(s + 0.35) - np.tanh(0.35)
        y = signal.sosfilt(signal.butter(3, 3900 / (FS / 2), output="sos"), y)
        return signal.sosfilt(signal.butter(1, 150 / (FS / 2), "highpass", output="sos"), y)

    def breath(n):
        t = np.arange(n) / FS
        y = noise(n, 32, 700, 9000)
        r = sum(g * signal.sosfilt(signal.butter(2, [f * 0.94 / (FS / 2), f * 1.06 / (FS / 2)], "bandpass", output="sos"), noise(n, 320 + i)) for i, (f, g) in enumerate(((1000, 3.2), (2000, 1.6), (3000, 1.0))))
        return (0.55 * y + r + 0.5 * np.sin(2 * np.pi * 1000 * t)) * np.minimum(1, t / 0.012)

    def steam(n):
        t = np.arange(n) / FS
        tone = np.sin(2 * np.pi * 500 * t) + 0.25 * np.sin(2 * np.pi * 1500 * t + 1) + 0.06 * np.sin(2 * np.pi * 2500 * t)
        air = signal.sosfilt(signal.butter(2, [1450 / (FS / 2), 1750 / (FS / 2)], "bandpass", output="sos"), noise(n, 33)) * 2.2
        air += signal.sosfilt(signal.butter(2, [2350 / (FS / 2), 2950 / (FS / 2)], "bandpass", output="sos"), noise(n, 34)) * 0.9
        return (tone * np.minimum(1, t / 0.018) + 0.42 * air + 0.05 * noise(n, 35, 3000)) * np.minimum(1, t / 0.008)

    def nail(n):
        t = np.arange(n) / FS
        teeth = 0.35 + 0.65 * (0.5 + 0.5 * signal.sawtooth(2 * np.pi * 95 * t * (1 + 1.6 * t), 0.15))
        return noise(n, 14, 1800, 12000) * teeth * np.sin(np.pi * np.clip(t / (n / FS), 0, 1)) ** 0.6

    def harmo(n):
        table = [(500, 1.0, 3.0), (1000, 0.55, 2.2), (1500.6, 0.35, 1.5), (2002, 0.16, 1.0), (2504, 0.10, 0.7), (3506, 0.05, 0.4)]
        return modes(n, table, 38) + 0.35 * click(n, 38, 1500, 9000, 2.0)

    def egtr(f0, seed):
        def f(n):
            return string(n, f0, 0.09, 0.21, 4500, 2.6, seed=seed) + 0.9 * click(n, seed, 1900, 6500, 7.0) + 0.5 * click(n, seed + 1, 2400, 3300, 16.0)
        return f

    def bass(kind, f0, seed):
        def f(n):
            if kind == "pick":
                return string(n, f0, 0.14, 0.28, 900, 5.0, seed=seed) + 0.25 * click(n, seed, 700, 2600, 3.5)
            if kind == "pop":
                return string(n, f0, 0.07, 0.15, 2200, 4.0, seed=seed) + 1.0 * click(n, seed, 1500, 4200, 5.0) + 0.4 * modes(n, [(2009, 1, .09), (2150, 1.6, .12), (2650, .8, .08), (3173, .8, .07)], seed)
            return string(n, f0, 0.2, 0.33, 1100, 4.0, seed=seed) + 0.8 * click(n, seed, 60, 300, 9.0) + 0.35 * click(n, seed + 1, 3200, 5200, 4.0)
        return f

    def r(lib, key, near, root, **k):
        return lambda n: cut(lib, key, near, root, n, L, **k)

    def both(a, b, g=1.0):
        return lambda n: mix(level(a(n)), g * level(b(n)))

    S = "Struck Membranophones/"
    A = [
        ("Marimba", 4096, r(V, IDIO + "Marimba/|_C2_loud", 131, 125), (-41, -5, -21, -12, -2, -15, -21, -28, -46), (0, 0, 0, -2, -4, -6, -9, -16)),
        ("Vibes", 4096, r(V, "Vibraphone/Hard|_B3_v3", 494, 500), (-44, -49, -41, -2, -17, -5, -17, -12, -32), (0, 0, -3, -4, -8, -14, -23, -38)),
        ("Xylo 1", 4096, r(V, "Xylophone/Hard|_G3_ff", 394, 250), (-45, -49, -12, -37, -23, -9, -1, -14, -42), (0, -10, -16, -16, -17, -20, -24, -31)),
        ("Xylo 2", 4096, r(V, "Xylophone/Hard|_C4_ff", 526, 500), (-53, -43, -40, -9, -24, -21, -1, -10, -31), (0, -7, -13, -16, -20, -26, -34, -43)),
        ("Log Bass", 8192, both(r(V, "Slit Drum/LogDrumLo_MedM_v3", None, 1, keep_pitch=True), lambda n: modes(n, [(63, .25, .5), (125, .3, .4), (190.5, 1, .45), (254, .7, .4), (317, .16, .3), (447, .16, .2)], 5), 1.1), (-31, -16, -1, -13, -15, -19, -17, -23, -33), (-2, 0, -5, -6, -8, -14, -23, -36)),
        ("Hammer", 2048, r(V, "BrakeDrum1_Hammer_v3", None, 1, keep_pitch=True), (-40, -37, -18, -15, -15, -8, -2, -11, -31), (0, -1, -1, -2, -4, -6, -8, -15)),
        ("Wood Drum", 2048, r(C, "ethnic/giant/sticks/|_fff_1", None, 1, keep_pitch=True), (-45, -39, -34, -5, -3, -10, -13, -20, -28), (-1, 0, 0, -3, -7, -9, -9, -17)),
        ("Kalimba", 2048, r(V, "Kalimba, Kenya|_B3_k3", 493, 500), (-26, -24, -27, -7, -11, -8, -3, -11, -25), (0, -3, -7, -10, -12, -15, -15, -23)),
        ("Pluck", 2048, r(V, "Dan Tranh/Normal/B3_ff", 487, 500), (-29, -23, -16, -6, -6, -6, -9, -10, -16), (0, -1, -7, -13, -19, -24, -30, -39)),
        ("Chink", 2048, r(V, "triangle1_hit_mp_muted1", None, 1, keep_pitch=True), (-40, -36, -30, -20, -12, -8, -4, -6, -13), (0, -4, -8, -12, -15, -18, -22, -30)),
        ("Agogo", 2048, r(V, "Agogo Bells/Agogo_Low_v2", 1046, 1000), (-44, -38, -28, -16, -3, -6, -9, -14, -22), (0, -2, -5, -7, -9, -12, -16, -24)),
        ("Triangle", 4096, r(V, "triangle1_hit_mf_pt2", None, 1, keep_pitch=True), (-50, -46, -40, -28, -18, -9, -5, -3, -9), (0, -2, -3, -4, -5, -7, -11, -20)),
        ("Bells", 4096, both(r(V, "Hand Chimes/sus_C5", 1047, 1000), r(V, "Tubular Glockenspiel/C1_loud1", 2091, 2004), 0.7), (-50, -46, -36, -20, -4, -7, -6, -8, -16), (0, -1, -2, -3, -4, -6, -10, -20)),
        ("Nail File", 2048, nail, (-50, -46, -38, -28, -18, -9, -4, -4, -9), (-6, -2, 0, 0, -1, -2, -5, -14)),
        ("Pick", 2048, both(r(V, "Strumstick/Finger|_B2_vl3_rr1", 247, 250), lambda n: click(n, 15, 1700, 9000, 5.0), 0.8), (-40, -30, -10, -8, -9, -7, -5, -8, -14), (0, -4, -8, -11, -14, -17, -21, -30)),
        ("Low Piano", 8192, r(V, "Steinway B/NoSus|_C1_|vl4", 65.4, 62.5), (-17, -6, -5, -7, -10, -14, -19, -30, -48), (0, 0, -1, -2, -3, -5, -9, -18)),
        ("Mid Piano", 8192, r(V, "Steinway B/NoSus|_C4_|vl4", 262, 250), (-32, -22, -3, -6, -8, -12, -17, -27, -46), (0, -1, -2, -3, -5, -7, -12, -21)),
        ("High Piano", 8192, r(V, "Steinway B/NoSus|_C5_|vl4", 523, 500), (-32, -26, -22, -2, -10, -8, -11, -22, -45), (0, -2, -3, -4, -6, -9, -14, -23)),
        ("Harpsichord", 8192, r(V, "Harpsichord, French/Sustains|_C2_", 130.8, 125), (-25, -5, -12, -7, -8, -9, -12, -12, -21), (-1, 0, -1, -2, -4, -10, -19, -33)),
        ("Harp", 4096, r(V, "Concert Harp|_B5_f1", 988, 1000), (-53, -47, -31, -15, -1, -11, -8, -28, -52), (0, 0, -2, -3, -5, -9, -14, -22)),
        ("Organ Perc", 4096, org, (-51, -33, -21, -6, -4, -4, -37, -44, -51), (0, 0, -1, -2, -6, -12, -19, -32)),
        ("Steel Pluck", 4096, r(V, "Strumstick/Finger|_D2_vl3_rr1", 147, 125), (-46, -18, -3, -7, -11, -10, -16, -15, -26), (-1, 0, -1, -2, -3, -7, -11, -20)),
        ("Nylon Pluck", 4096, r(V, "Folk Harp|_C3_v3_RR1", 261.6, 250), (-46, -23, -2, -5, -24, -25, -29, -38, -50), (0, -1, -2, -3, -8, -14, -22, -37)),
        ("E. Guitar 1", 4096, egtr(125, 24), (-37, -25, -35, -18, -17, -12, -1, -10, -32), (-3, 0, -3, -3, -8, -9, -19, -41)),
        ("E. Guitar 2", 4096, egtr(250, 25), (-46, -39, -24, -6, -9, -12, -3, -13, -42), (-4, 0, -4, -5, -8, -14, -20, -31)),
        ("Dirt", 4096, dirt, (-34, -16, -4, -6, -12, -9, -11, -35, -58), (-5, 0, -1, -3, -3, -6, -15, -26)),
        ("Pick Bass", 4096, bass("pick", 62.5, 27), (-11, -4, -6, -9, -12, -15, -23, -37, -56), (-2, -1, 0, 0, -1, -3, -8, -16)),
        ("Pop Bass", 4096, bass("pop", 62.5, 28), (-7, -8, -5, -18, -17, -9, -9, -19, -38), (0, -4, -4, -4, -5, -8, -12, -21)),
        ("Thump", 4096, bass("thump", 125, 29), (-25, -5, -9, -3, -18, -20, -15, -21, -37), (0, 0, 0, 0, -1, -4, -8, -15)),
        ("Upright", 4096, r(C, "Solo Contrabass/Pizz|_A1_|v1_rr1", 110, 119.4), (-29, -2, -6, -18, -18, -29, -41, -49, -54), (-12, -7, -1, 0, -2, -7, -12, -20)),
        ("Clarinet", 4096, r(C, "Clarinet/stac|_A#3_v2_rr1", 465, 500), (-60, -55, -53, -3, -31, -3, -15, -37, -56), (-19, -4, 0, 0, -1, -3, -7, -15)),
        ("Breath", 4096, breath, (-50, -46, -36, -20, -4, -7, -8, -12, -20), (-3, 0, 0, -1, -2, -4, -8, -17)),
        ("Steam", 4096, steam, (-56, -51, -34, -1, -9, -11, -21, -32, -42), (-7, -1, 0, 0, -1, -3, -8, -18)),
        ("Flute High", 4096, r(C, "Flute/stac|_C5_v2_rr1", 1050, 1000), (-55, -48, -38, -24, -1, -10, -18, -26, -38), (-8, -1, 0, -1, -2, -4, -8, -17)),
        ("Flute Low", 4096, r(C, "Flute/stac|_C4_v2_rr1", 523, 500), (-55, -48, -36, -2, -7, -13, -21, -30, -42), (-8, -1, 0, -1, -2, -4, -8, -17)),
        ("Guiro", 2048, r(V, "Guiro/Guiro_Hit_rr1", None, 1, keep_pitch=True), (-50, -44, -34, -20, -8, -5, -5, -9, -16), (-3, -1, 0, 0, -2, -4, -8, -18)),
        ("Bamboo Flute", 2048, r(V, "Baroque Alto Recorder/Staccato|_C5_rr1", 1046, 1000), (-55, -48, -36, -16, -1, -12, -12, -18, -28), (-6, 0, 0, -1, -2, -3, -6, -15)),
        ("Harmonics", 4096, harmo, (-54, -48, -36, -2, -7, -10, -17, -26, -40), (0, 0, -1, -2, -3, -5, -10, -19)),
        ("Lips 1", 2048, r(C, "OldTrombone/Buzz|_C2_v2", 131, 125, skip=0.2), (-51, -34, -13, -11, -1, -11, -29, -40, -54), (-3, 0, 0, 0, -1, -2, -5, -14)),
        ("Lips 2", 2048, r(C, "OldTrombone/Buzz|_A#2_v2", 233, 250, skip=0.2), (-54, -44, -22, -9, -3, -6, -24, -36, -50), (-3, 0, 0, 0, -1, -2, -5, -14)),
        ("Trumpet", 4096, r(C, "Trumpet/stac|_A#3_v3_rr1", 466, 500), (-55, -48, -36, -8, -5, -5, -10, -20, -34), (-5, 0, 0, -1, -2, -4, -8, -17)),
        ("Trombones", 4096, r(C, "Tenor Trombone/stac|_A#2_v4_rr1", 233, 250), (-52, -38, -10, -7, -5, -7, -13, -24, -40), (-6, -1, 0, 0, -1, -3, -8, -17)),
        ("Contrabass", 4096, r(C, "Solo Contrabass/Spic|_C1_v3_rr1", 65.4, 62.5), (-16, -8, -5, -6, -8, -12, -18, -26, -40), (-5, -1, 0, 0, -1, -3, -8, -17)),
        ("Cello", 4096, r(C, "Cello Section/spic|_B1_v2_RR1", 123.5, 125), (-44, -12, -6, -6, -8, -10, -13, -22, -36), (-5, -1, 0, 0, -1, -3, -8, -17)),
        ("Violin Bow", 4096, r(C, "Solo Violin/Arco Vib|_C5_f", 523, 500), (-54, -46, -34, -9, -6, -7, -7, -12, -24), (-9, -3, -1, 0, -1, -3, -8, -17)),
        ("Violins", 4096, r(C, "Violin Section/Spic|_C4_v2_rr1", 523, 500), (-52, -44, -30, -8, -6, -7, -8, -13, -24), (-6, -1, 0, 0, -1, -3, -8, -17)),
        ("Pizz", 4096, both(r(C, "Violin Section/Pizz|_C4_v2_rr1", 523, 500), r(C, "Cello Section/pizzT|_C3_v2_RR1", 261, 250), 0.5), (-52, -35, -12, -4, -3, -18, -30, -45, -56), (-1, 0, -3, -5, -8, -13, -22, -38)),
    ]
    return A


# ---------------------------------------------------------------------------------------------- the twenty-nine loops

def loops(L):
    h = harmonics_of
    drawbars = np.zeros(32)
    for k, a in ((1, .8), (3, .75), (2, .9), (4, .55), (6, .4), (8, .45), (10, .18), (12, .2), (16, .3)):
        drawbars[k - 1] = a
    hi_org = np.zeros(16)
    for k, a in ((1, 1), (2, .7), (3, .25), (4, .5), (6, .16), (8, .28)):
        hi_org[k - 1] = a
    lo_org = np.zeros(40)
    for k, a in ((1, 1), (2, .8), (3, .5), (4, .35), (5, .12), (6, .2), (8, .16), (10, .06), (12, .05)):
        lo_org[k - 1] = a
    ep1 = np.array([1, .28, .05, .05, .012, .01, .015, .006, .004] + [0] * 5 + [.05, .02])
    ep2 = np.array([1, .55, .22, .10, .06, .04, .05, .03, .012] + [0] * 4 + [.06, .09, .03])
    clav = tilt(60, 0.75, 0.13)
    clav[1::2] *= 0.8
    harp = np.interp(np.arange(1, 90), np.arange(1, 61), h(V, "Harpsichord, French/Sustains|_C1_", 65.4, L, 60, 0.15, 0.5)[:60])
    eb1 = tilt(40, 1.25, 0.18)
    eb2 = tilt(60, 0.95, 0.09)
    eb3 = tilt(24, 1.7, 0.27)
    ab = np.array([1, .45, .14, .10, .05, .03, .02, .01])
    eg = tilt(48, 1.05, 0.21)
    cello = h(C, "Cello Section/susvib|_C1_v3_1", 65.4, L, 60)
    violin = h(C, "Solo Violin/Arco Vib|_C4_f", 261.6, L, 50)
    reed = h(C, "Oboe/Sus/|_D3_v3", 294, L, 30)
    reed = np.interp(np.linspace(0, len(reed) - 1, 3 * len(reed)), np.arange(len(reed)), reed) * tilt(3 * len(reed), 0.15)
    sax1 = h(V, "Tenor Saxophone/Non-Vibrato|_C2_vl2", 130.8, L, 60)
    sax2 = h(V, "Tenor Saxophone/Non-Vibrato|_C3_vl3", 261.6, L, 40)
    aah = vowel(128, ((760, 150, 0), (1180, 170, -4), (2750, 280, -17), (3500, 350, -22)), 0.55)
    ooh = vowel(1024, ((330, 90, 0), (760, 110, -9), (2450, 260, -31), (3300, 350, -36)), 0.7)
    male1 = vowel(256, ((640, 110, 0), (1080, 130, -5), (2500, 220, -20), (3300, 300, -23)), 0.75)
    male2 = vowel(256, ((520, 90, 0), (900, 110, -6), (2400, 200, -24), (3000, 260, -26)), 0.85)
    R = [
        ("Drawbars", cycle(512, drawbars)), ("High Organ", cycle(128, hi_org)), ("Low Organ", cycle(256, lo_org)),
        ("E. Piano 1", cycle(256, ep1)), ("E. Piano 2", cycle(256, ep2)), ("Clavi", cycle(512, clav)), ("Harpsi Loop", cycle(512, harp)),
        ("E. Bass 1", cycle(512, eb1)), ("A. Bass", cycle(256, ab)), ("E. Bass 2", cycle(512, eb2)), ("E. Bass 3", cycle(512, eb3)), ("E. Guitar Loop", cycle(256, eg)),
        ("Cello Loop", cycle(512, np.r_[cello, np.zeros(0)])), ("Violin Loop", cycle(128, violin)), ("Reed", cycle(512, reed)), ("Sax 1", cycle(256, sax1)), ("Sax 2", cycle(256, sax2)),
        ("Aah", cycle(128, aah)), ("Ooh", cycle(1024, ooh)), ("Male 1", cycle(256, male1)),
    ]
    # seven glassy clusters; the first one's centres are those of a struck glass bar, the others climb from it
    G = [
        ((2210, 1.0, 5), (3790, .55, 5), (5680, .95, 7), (6130, .9, 6), (9850, .4, 6), (11900, .12, 6)),
        ((2650, .55, 3), (3990, 1.0, 4), (5330, .75, 4), (6660, .35, 5), (8010, .6, 5), (10670, .3, 6), (12600, .12, 6)),
        ((3010, .5, 4), (4520, .95, 5), (6020, .55, 4), (7540, .9, 6), (9050, .5, 5), (11300, .32, 7)),
        ((3560, .6, 6), (5010, .4, 4), (7090, 1.0, 7), (8840, .6, 6), (10600, .45, 6), (12700, .22, 6)),
        ((4010, .3, 3), (6010, .6, 4), (8020, 1.0, 5), (9200, .55, 5), (10900, .6, 7), (13000, .3, 5)),
        ((5200, .4, 5), (7300, .45, 5), (9330, 1.0, 7), (10400, .7, 6), (12200, .6, 7), (13400, .25, 4)),
        ((6100, .25, 4), (8700, .5, 5), (10300, .9, 7), (11600, 1.0, 8), (12800, .7, 7), (13700, .35, 5)),
    ]
    R += [(f"Spectrum {i + 1}", spectrum(g, 680 + i)) for i, g in enumerate(G)]
    R += [("Male 2", cycle(256, male2))]
    n = noise(16384 + 2048, 76, 40)
    w = np.linspace(0, np.pi / 2, 2048)
    loop = n[:16384].copy()  # its last words run into the first ones
    loop[:2048] = loop[:2048] * np.sin(w) + n[16384:] * np.cos(w)
    R += [("Noise", loop)]
    return R


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--vcsl", required=True)
    ap.add_argument("--vsco", required=True)
    ap.add_argument("--cache", default=os.path.join(ROOT, "reference", "cache"))
    ap.add_argument("--report", action="store_true")
    a = ap.parse_args()
    L = Library({V: a.vcsl, C: a.vsco}, a.cache)
    L.log = []
    mem, names, starts = [], [], []
    at = 0
    for i, (name, n, make, want, env) in enumerate(attacks(L)):
        y = make(n)
        y = level(y)
        y = balance(y, want)
        y = envelope(y, env)
        y = balance(y, want, rounds=3)
        y = level(fade(y, 6, n // 10))
        if a.report:
            print("%2d %-12s rms %5.1f  bands %s | want %s" % (i + 1, name, 10 * np.log10((y**2).mean()), " ".join("%3.0f" % v for v in bands(y)), " ".join("%3.0f" % v for v in want)))
        mem.append(y)
        names.append((name, n))
        at += n
    assert at == 188416, at
    for name, y in loops(L):
        y = level(y - (0 if name == "Noise" else y.mean()), -2.0 if name != "Noise" else -1.0)
        mem.append(y)
        names.append((name, len(y)))
        at += len(y)
    assert at == 262144, at
    pcm = np.concatenate(mem)
    out = np.clip(np.round(pcm * 32767), -32767, 32767).astype("<i2")
    out.tofile(os.path.join(ROOT, "assets", "waves.bin"))
    if a.report:
        for k in L.log:
            print("  %-60s f0 %.1f" % (os.path.basename(k[1]), k[2]))
        print(hashlib.sha256(out.tobytes()).hexdigest()[:16], len(out), "words", len(names), "waves")


if __name__ == "__main__":
    main()
