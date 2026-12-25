"""The words the factory sounds are written in (see tools/gen_presets.py)."""

import copy

from voicing import FAMILY, VOICING

LETTERS = " ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890-"

PARTIAL = (
    "coarse fine kf lfo penv bend wave pcm pw pw_vel pw_lfo pw_depth pw_at cut res fkf bias_pt bias_lv "
    "fenv fvel fdkf ftkf ft1 ft2 ft3 ft4 ft5 fl1 fl2 fl3 fsus fend flfo fldep fat level vel abias_pt abias_lv "
    "t1 t2 t3 t4 t5 l1 l2 l3 sus end avf atkf alfo aldep aat"
).split()
COMMON = (
    "struct pe_vel pe_tkf pe_t1 pe_t2 pe_t3 pe_t4 pe_l0 pe_l1 pe_l2 pe_sus pe_end vib lever touch "
    "l1_wave l1_rate l1_delay l1_sync l2_wave l2_rate l2_delay l2_sync l3_wave l3_rate l3_delay l3_sync "
    "lf lg hf hq hg cho cho_rate cho_depth cho_bal on bal"
).split()
PATCH = (
    "mode split porta_mode hold_mode shift_u shift_l fine_u fine_l bend at_bend porta out rev rev_bal vol bal chase chase_lv chase_t"
).split()

P0 = dict(
    coarse=36, fine=50, kf=11, lfo=1, penv=0, bend=2, wave=1, pcm=0, pw=0, pw_vel=7, pw_lfo=2, pw_depth=0, pw_at=7, cut=100, res=0, fkf=10, bias_pt=0, bias_lv=7,
    fenv=0, fvel=0, fdkf=0, ftkf=0, ft1=0, ft2=0, ft3=0, ft4=0, ft5=0, fl1=100, fl2=100, fl3=100, fsus=100, fend=0, flfo=4, fldep=0, fat=7,
    level=90, vel=62, abias_pt=0, abias_lv=12, t1=0, t2=0, t3=0, t4=0, t5=25, l1=100, l2=100, l3=100, sus=100, end=0, avf=0, atkf=0, alfo=2, aldep=0, aat=7,
)  # fmt: skip
C0 = dict(
    struct=0, pe_vel=0, pe_tkf=0, pe_t1=0, pe_t2=0, pe_t3=0, pe_t4=0, pe_l0=50, pe_l1=50, pe_l2=50, pe_sus=50, pe_end=50, vib=0, lever=35, touch=0,
    l1_wave=0, l1_rate=78, l1_delay=0, l1_sync=0, l2_wave=0, l2_rate=55, l2_delay=0, l2_sync=0, l3_wave=0, l3_rate=45, l3_delay=0, l3_sync=0,
    lf=8, lg=12, hf=12, hq=2, hg=12, cho=0, cho_rate=50, cho_depth=50, cho_bal=0, on=3, bal=50,
)  # fmt: skip
T0 = dict(mode=1, split=24, porta_mode=2, hold_mode=2, shift_u=24, shift_l=24, fine_u=50, fine_l=50, bend=2, at_bend=12, porta=30, out=0, rev=0, rev_bal=25, vol=100, bal=50, chase=0, chase_lv=70, chase_t=25)

# ------------------------------------------------------------------------------------------------ the wave memory

ATTACKS = (
    "marimba vibes xylo1 xylo2 logbass hammer wood kalimba pluck chink agogo triangle bells nail pick lowpiano midpiano highpiano harpsi harp orgclick "
    "steel nylon guitar1 guitar2 dirt pickbass pop thump upright clarinet breath steam flutehi flutelo guiro bamboo harmonics lips1 lips2 trumpet bones "
    "contra cello bow violins pizz"
).split()
LOOPS = "drawbars hiorgan loorgan ep1 ep2 clavi harpsiloop ebass1 abass ebass2 ebass3 gtrloop celloloop violinloop reed sax1 sax2 aah ooh male1 spec1 spec2 spec3 spec4 spec5 spec6 spec7 male2 noise".split()
RUNS = [f"run{i}" for i in range(1, 25)]
NUMBER = {n: i for i, n in enumerate(ATTACKS + LOOPS + RUNS)}
# octaves above the played key at which a wave speaks when read as it is (its own pitch is 125 Hz times a power of two)
HOME = dict(
    marimba=-1, vibes=1, xylo1=0, xylo2=1, logbass=-2, kalimba=1, pluck=1, agogo=2, bells=2, pick=0, lowpiano=-2, midpiano=0, highpiano=1, harpsi=-1, harp=2, orgclick=1,
    steel=-1, nylon=0, guitar1=-1, guitar2=0, dirt=-1, pickbass=-2, pop=-2, thump=-1, upright=-1, clarinet=1, breath=2, steam=1, flutehi=2, flutelo=1, bamboo=2, harmonics=1,
    lips1=-1, lips2=0, trumpet=1, bones=0, contra=-2, cello=-1, bow=1, violins=1, pizz=1,
    drawbars=-2, hiorgan=0, loorgan=-1, ep1=-1, ep2=-1, clavi=-2, harpsiloop=-2, ebass1=-2, abass=-1, ebass2=-2, ebass3=-2, gtrloop=-1, celloloop=-2, violinloop=0, reed=-2,
    sax1=-1, sax2=-1, aah=0, ooh=-3, male1=-1, male2=-1,
)  # fmt: skip


def bend_to(o, s):
    c = 36 + 12 * o + s
    while c > 72:
        c -= 12
    while c < 0:
        c += 12
    return c


def amp(a):
    keys = ("t1", "l1", "t2", "l2", "t3", "l3", "t4", "sus", "t5")
    return dict(zip(keys, a))


def flt(e):
    keys = ("fenv", "ft1", "fl1", "ft2", "fl2", "ft3", "fl3", "ft4", "fsus", "ft5")
    return dict(zip(keys, e))


def partial(base, a=None, e=None, v=None, **k):
    p = dict(base)
    if a:
        p.update(amp(a))
    if e:
        p.update(flt(e))
    if v is not None:
        p["vel"] = 50 + v
    p.update(k)
    return p


def saw(o=0, s=0, f=0, **k):
    """A sawtooth at the played key. (Its wave has two teeth to the period, hence the octave.)"""
    return partial(dict(wave=1, coarse=bend_to(o - 1, s), fine=50 + f), **k)


def pul(o=0, s=0, f=0, **k):
    return partial(dict(wave=0, coarse=bend_to(o, s), fine=50 + f), **k)


def mem(n, o=0, s=0, f=0, **k):
    return partial(dict(pcm=NUMBER[n], coarse=bend_to(o - HOME.get(n, 0), s), fine=50 + f), **k)


# ------------------------------------------------------------------------------------------------ envelopes: T1 L1 T2 L2 T3 L3 T4 Sus T5


def perc(d, r=None, l1=100):
    """Struck: away it goes. d 40 is a tick, 60 a marimba, 75 a bell."""
    return (0, l1, d, max(0, l1 - 32), d + 4, max(0, l1 - 62), d + 6, 0, r if r is not None else max(20, d - 12))


def piano(d, r=30, s=0, l1=100):
    """Struck, then held back: a quick first drop and a long second one."""
    return (0, l1, d - 18, l1 - 14, d + 4, l1 - 42, d + 10, s, r)


def pad(t, r=62, s=92):
    return (t, 100, 62, 98, 62, 95, 62, s, r)


def hold(r=25, s=100, a=0):
    return (a, 100, 30, 100, 30, 100, 30, s, r)


def dip(d, s, r=30, a=0):
    """Speaks, then settles at a lower level."""
    return (a, 100, d, (100 + s) // 2, d + 5, s + 3, d + 8, s, r)


def swell(t, r=65):
    """Nothing at first, then more and more."""
    return (0, 0, t, 55, t, 85, t, 100, r)


# ------------------------------------------------------------------------------------------------ what two partials share

CHORUS = dict(c1=0, c2=1, fl1=2, fl2=3, fb=4, trem=5, ctrem=6, dim=7)
STRUCT = {"SS": 0, "SSr": 1, "PS": 2, "PSr": 3, "SPr": 4, "PP": 5, "PPr": 6}
WAVES = dict(tri=0, saw=1, sq=2, rnd=3)


def tone(name, p1, p2, cho=None, low=None, high=None, vib=None, l1=None, l2=None, l3=None, pe=None, ring=False, bal=50, **k):
    """cho (type, balance[, rate, depth]); low (index, dB); high (index, Q index, dB); vib (depth, lever, pressure);
    l1-l3 (wave, rate, delay, sync); pe (L0, T1, L1, T2, L2, T3, sustain, T4, end) with levels from -50 to 50."""
    c = dict(C0)
    kinds = ("P" if "pcm" in p1 else "S") + ("P" if p2 is not None and "pcm" in p2 else "S")
    if kinds == "SP" and not ring:
        # a synthesized first and a remembered second only exist ring-modulated: turn them round
        p1, p2, kinds, bal = p2, p1, "PS", 100 - bal
    c["struct"] = STRUCT[kinds + ("r" if ring else "")]
    if p2 is None:
        p2, c["on"] = dict(p1), 1
    if cho:
        c["cho"], c["cho_bal"] = CHORUS[cho[0]], cho[1]
        if len(cho) > 2:
            c["cho_rate"], c["cho_depth"] = cho[2], cho[3]
    if low:
        c["lf"], c["lg"] = low[0], 12 + low[1]
    if high:
        c["hf"], c["hq"], c["hg"] = high[0], high[1], 12 + high[2]
    if vib:
        c["vib"], c["lever"], c["touch"] = vib
    for i, l in ((1, l1), (2, l2), (3, l3)):
        if l:
            c[f"l{i}_wave"], c[f"l{i}_rate"], c[f"l{i}_delay"], c[f"l{i}_sync"] = WAVES[l[0]], l[1], l[2], l[3]
    if pe:
        for n, v in zip(("pe_l0", "pe_t1", "pe_l1", "pe_t2", "pe_l2", "pe_t3", "pe_sus", "pe_t4", "pe_end"), pe):
            c[n] = v + 50 if "_l" in n or n in ("pe_sus", "pe_end") else v
    c["bal"] = bal
    c.update(k)
    return dict(name=name, p1=p1, p2=p2, c=c)


ROOMS = {
    n: i
    for i, n in enumerate(
        "hall1 hall2 hall3 chapel box metal room1 room2 room3 room4 echo112 cross180 cross225 cross149 gate1 gate2 bright cave steelpan echo248 echo338 cross157 cross252 "
        "cross137 gate3 reverse1 reverse2 slap1 slap2 slap3 twisted space".split()
    )
}
SOUNDS = []


def sound(name, kind, hint, upper, lower=None, rev=("hall1", 25), bass=False, **k):
    t = dict(T0)
    t["rev"], t["rev_bal"] = ROOMS[rev[0]], rev[1]
    if lower is None:
        t["mode"] = 0
        lower = upper
    t.update(k)
    s = copy.deepcopy(dict(name=name, kind=kind, hint=hint, upper=upper, lower=lower, patch=t, bass=bass))
    SOUNDS.append(voiced(s, VOICING.get(name) or (FAMILY[kind], 0, 0, 0, 0, 0, 0, 0, 0)))


def voiced(s, v):
    cut, levels, high, low, chorus = v[0], v[1:5], v[5], v[6], v[7:9]
    clip = lambda x, a, b: min(b, max(a, x))  # noqa: E731
    for h, t in enumerate((s["upper"], s["lower"])):
        for i, p in enumerate((t["p1"], t["p2"])):
            p["level"] = clip(p.get("level", P0["level"]) + levels[2 * h + i], 0, 100)
            # a sine stays a sine
            if "pcm" not in p and p.get("cut", 100) > 39:
                p["cut"] = clip(p["cut"] + cut, 30, 100)
        c = t["c"]
        c["cho_bal"] = clip(c["cho_bal"] + chorus[h], 0, 100)
        flat = c["hg"] == 12
        c["hg"], c["lg"] = clip(c["hg"] + high, 0, 24), clip(c["lg"] + low, 0, 24)
        if flat and high:
            c["hf"], c["hq"] = 16, 1
    return s


def bytes_of(s, vol=None):
    b = bytearray(448)

    def put(at, names, base, d, first=0):
        extra = set(d) - set(names)
        assert not extra, (s["name"], extra)
        for i, n in enumerate(names):
            v = d.get(n, base[n])
            assert 0 <= v <= 127, (s["name"], n, v)
            b[at + first + i] = v

    def name(at, n, text):
        assert len(text) <= n, (s["name"], text)
        for i in range(n):
            b[at + i] = LETTERS.index(text[i]) if i < len(text) else 0

    for h, t in enumerate((s["upper"], s["lower"])):
        at = 192 * h
        put(at, PARTIAL, P0, t["p1"])
        put(at + 64, PARTIAL, P0, t["p2"])
        name(at + 128, 10, t["name"])
        put(at + 128, COMMON, C0, t["c"], 10)
    name(384, 18, s["name"])
    p = dict(s["patch"])
    if vol is not None:
        p["vol"] = vol
    put(384, PATCH, T0, p, 18)
    return bytes(b)
