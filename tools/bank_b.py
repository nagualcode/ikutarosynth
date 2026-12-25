"""The second sixty-four: pads and choirs, winds and leads, basses and plucks, things that move."""

from sounds import dip, hold, mem, pad, perc, piano, pul, saw, sound, swell, tone

# ================================================================================================ pads and choirs

sound("Warm Blanket", "Pads", "two saws, a slow hand on the filter, nothing to prove",
    tone("Wool", saw(0, f=-6, cut=43, res=3, a=pad(58, 62), e=(36, 70, 100, 68, 74, 66, 56, 66, 50, 62), level=98), saw(0, f=6, cut=43, res=3, a=pad(60, 62), e=(36, 72, 100, 68, 74, 66, 56, 66, 50, 62), level=98), cho=("c1", 56), low=(7, 4)),
    tone("Cotton", pul(-1, pw=30, pw_lfo=2, pw_depth=34, cut=42, a=pad(58, 62), level=84), pul(0, f=4, pw=24, pw_lfo=3, pw_depth=34, cut=43, a=pad(60, 62), level=82), cho=("c2", 54), l2=("tri", 46, 0, 0)),
    rev=("hall2", 34))

sound("Breathing Space", "Pads", "in for four, out for six",
    tone("In", saw(0, f=-5, cut=42, res=8, flfo=4, fldep=46, a=pad(62, 64), level=94, alfo=4, aldep=30), pul(0, f=5, pw=40, cut=42, res=8, flfo=4, fldep=46, a=pad(62, 64), level=88, alfo=4, aldep=30), cho=("c1", 56), l3=("tri", 24, 0, 1), low=(7, 3)),
    tone("Out", mem("noise", 0, coarse=36, kf=3, a=pad(66, 66), level=36), mem("ooh", 1, a=pad(64, 66), level=78), cho=("c2", 60), vib=(5, 30, 0), l1=("tri", 72, 50, 0)),
    rev=("hall3", 42), bal=55)

sound("Northern Lights", "Pads", "green, slow, and higher than one thinks",
    tone("Curtains", mem("spec2", -1, kf=9, a=(64, 86, 68, 78, 68, 70, 68, 64, 66), level=54), saw(0, f=-4, cut=44, res=10, flfo=4, fldep=40, a=pad(64, 66), level=88), cho=("c2", 62), l3=("tri", 34, 0, 0)),
    tone("Sky", pul(0, f=5, pw=50, pw_lfo=2, pw_depth=40, cut=44, a=pad(62, 66), level=88), mem("spec5", -1, kf=9, a=(70, 84, 68, 74, 68, 64, 68, 56, 66), level=40), cho=("c1", 60), l2=("tri", 38, 0, 0)),
    rev=("hall3", 46))

sound("Ooh Chorale", "Pads", "humming in the next room",
    tone("Oohs", mem("ooh", 0, f=-5, a=pad(46, 54), level=94, v=6), mem("ooh", 0, f=6, a=pad(50, 54), level=92, v=6), cho=("c1", 52), vib=(8, 35, 0), l1=("tri", 76, 42, 0)),
    tone("Mms", mem("male2", 0, f=2, a=pad(50, 56), level=82), pul(0, pw=0, cut=39, a=pad(48, 54), level=80), cho=("c2", 52), vib=(8, 35, 0), l1=("tri", 73, 46, 0), low=(8, 2)),
    rev=("hall2", 38))

sound("Monks at Dawn", "Pads", "low vowels, thick walls",
    tone("Monks", mem("male1", 0, f=-6, a=pad(54, 60), level=94, v=6), mem("male2", 0, f=5, a=pad(58, 60), level=94, v=6), cho=("c1", 48), vib=(6, 30, 0), l1=("tri", 70, 48, 0)),
    tone("Walls", mem("male2", -1, a=pad(58, 62), level=84), saw(-1, cut=40, a=pad(56, 62), level=80), cho=("c2", 50), low=(6, 3)),
    rev=("chapel", 48))

sound("Airy Fifths", "Pads", "one key, two notes, plenty of sky",
    tone("Root", saw(0, f=-5, cut=45, a=pad(56, 60), e=(24, 62, 100, 64, 70, 64, 60, 64, 54, 60), level=94), mem("aah", 0, f=4, a=pad(56, 60), level=66), cho=("c1", 56)),
    tone("Fifth", saw(0, 7, f=4, cut=44, a=pad(60, 60), level=86), mem("breath", 1, 7, a=dip(56, 30, 40, 20), level=44), cho=("c2", 58)),
    rev=("hall2", 40), bal=54)

sound("Slow Tide", "Pads", "the filter comes in twice a day",
    tone("Tide", saw(0, f=-7, cut=38, res=14, a=pad(60, 68), e=(74, 90, 100, 78, 30, 78, 80, 78, 40, 68), level=98), saw(0, f=7, cut=38, res=14, a=pad(60, 68), e=(74, 92, 100, 78, 30, 78, 80, 78, 40, 68), level=98), cho=("c1", 54), low=(6, 4)),
    tone("Sand", mem("noise", 0, coarse=30, kf=3, a=(76, 70, 76, 30, 78, 64, 78, 40, 70), level=34), pul(-1, pw=20, cut=41, a=pad(58, 68), level=86), cho=("c2", 56)),
    rev=("hall3", 44))

sound("Glass Choir", "Pads", "they breathe out snow",
    tone("Choir", mem("aah", 0, f=-3, a=pad(50, 60), level=88), pul(0, f=5, pw=14, cut=47, res=9, a=pad(52, 60), level=84), cho=("c1", 56), vib=(7, 35, 0), l1=("tri", 74, 42, 0)),
    tone("Glass", mem("bells", 1, a=perc(64, 60), level=60, v=18), mem("spec3", -1, kf=9, a=(48, 88, 64, 78, 66, 68, 66, 60, 60), level=54), cho=("c2", 60)),
    rev=("hall3", 44), bal=56)

sound("Future Memory", "Pads", "tomorrow as it looked in 1988",
    tone("Tomorrow", pul(0, f=-5, pw=34, pw_lfo=2, pw_depth=44, cut=50, res=6, a=pad(54, 62), e=(34, 64, 100, 66, 70, 66, 50, 66, 46, 62), level=94), saw(1, f=5, cut=46, a=pad(58, 62), level=76), cho=("c1", 58), l2=("tri", 50, 0, 0)),
    tone("Yesterday", mem("ep2", 0, a=piano(68, 56), level=58, v=18), mem("spec6", -2, a=(60, 80, 66, 72, 68, 62, 68, 52, 62), level=46), cho=("c2", 58)),
    rev=("hall2", 42), bal=56)

sound("Dimension Pad", "Pads", "does not move, only widens",
    tone("Wide", saw(0, f=-3, cut=50, a=pad(50, 56), level=94), saw(0, f=4, cut=50, a=pad(50, 56), level=94), cho=("dim", 72), low=(7, 2)),
    tone("Wider", pul(0, pw=30, cut=48, a=pad(52, 56), level=84), saw(1, cut=44, a=pad(54, 56), level=72), cho=("dim", 80), high=(18, 1, 3)),
    rev=("hall1", 30))

sound("Halo", "Pads", "mostly light",
    tone("Light", pul(1, f=-4, pw=0, cut=40, a=pad(64, 66), level=86), mem("aah", 1, f=4, a=pad(66, 66), level=54), cho=("c1", 60), vib=(6, 30, 0), l1=("tri", 73, 50, 0)),
    tone("Mostly", mem("spec7", -2, kf=9, a=(66, 80, 68, 72, 68, 64, 68, 56, 66), level=44), saw(0, f=0, cut=42, a=pad(60, 66), level=84), cho=("c2", 62)),
    rev=("bright", 44), bal=52)

sound("Velvet PWM", "Pads", "a pulse that cannot decide how wide it is",
    tone("Pulse", pul(0, f=-6, pw=40, pw_lfo=2, pw_depth=56, cut=52, a=pad(46, 56), level=96), pul(0, f=6, pw=40, pw_lfo=3, pw_depth=56, cut=52, a=pad(48, 56), level=96), cho=("c1", 46), l2=("tri", 54, 0, 0)),
    tone("Width", pul(-1, f=0, pw=30, pw_lfo=4, pw_depth=50, cut=46, a=pad(46, 56), level=88), pul(1, f=4, pw=30, pw_lfo=5, pw_depth=50, cut=48, a=pad(50, 56), level=70), cho=("c2", 48), l3=("tri", 48, 0, 0), low=(7, 3)),
    rev=("hall1", 30))

sound("Angel Breath", "Pads", "half voice, half air",
    tone("Air", mem("breath", 1, a=dip(54, 46, 50, 24), level=62), mem("noise", 0, coarse=60, kf=5, a=(56, 64, 60, 52, 62, 46, 62, 42, 58), level=34), cho=("c2", 56)),
    tone("Voice", mem("aah", 0, f=-4, a=pad(52, 60), level=90), mem("ooh", 1, f=5, a=pad(56, 60), level=84), cho=("c1", 58), vib=(8, 35, 0), l1=("tri", 74, 44, 0)),
    rev=("hall3", 46), bal=46)

sound("Sweep City", "Pads", "lean on one low chord and count the street lamps",
    tone("Avenue", saw(-1, f=-6, cut=36, res=26, a=pad(40, 66), e=(96, 88, 100, 82, 20, 80, 60, 80, 24, 66), level=98), saw(-1, f=6, cut=36, res=26, a=pad(40, 66), e=(96, 90, 100, 82, 20, 80, 60, 80, 24, 66), level=98), cho=("c1", 48), low=(4, 4)),
    tone("Lamps", saw(0, f=0, cut=38, res=22, a=pad(48, 66), e=(90, 94, 100, 80, 30, 80, 50, 80, 26, 66), level=84), pul(-1, pw=50, cut=40, res=20, a=pad(44, 66), level=78), cho=("c2", 54)),
    rev=("gate2", 60))

sound("Resonant Cave", "Pads", "water, stone, whistle",
    tone("Water", saw(0, f=-4, cut=38, res=28, flfo=4, fldep=70, a=pad(50, 64), e=(40, 70, 100, 70, 60, 70, 40, 70, 40, 62), level=92), pul(0, f=5, pw=60, cut=38, res=28, flfo=5, fldep=70, a=pad(54, 64), level=86), cho=("c1", 50), l3=("rnd", 58, 0, 0)),
    tone("Stone", saw(-1, cut=40, res=8, a=pad(56, 66), level=88), mem("spec1", -2, a=(60, 78, 66, 60, 70, 40, 70, 24, 66), level=48), cho=("c2", 56), low=(5, 3)),
    rev=("cave", 46))

sound("New Age Dawn", "Pads", "a mountain, a cassette, a healthy margin",
    tone("Mountain", saw(0, f=-5, cut=43, a=swell(66, 66), level=92), mem("aah", 0, f=5, a=swell(68, 66), level=66), cho=("c1", 58), low=(7, 4), vib=(5, 30, 0), l1=("tri", 73, 50, 0)),
    tone("Cassette", mem("harp", 0, a=perc(60, 58), level=88, v=18), mem("flutehi", 0, a=hold(40), level=48, v=14), cho=("c2", 50)),
    rev=("hall3", 48), bal=52)

# ================================================================================================ winds and brass, leads

sound("Golden Brass", "Winds & Leads", "polished on the inside too",
    tone("Bell", saw(0, f=-5, cut=43, res=2, penv=1, a=dip(54, 86, 40, 26), e=(62, 38, 100, 54, 66, 58, 54, 62, 48, 44), fvel=60, level=98, v=12), saw(0, f=5, cut=43, res=2, penv=1, a=dip(54, 86, 40, 28), e=(62, 40, 100, 54, 66, 58, 54, 62, 48, 44), fvel=60, level=98, v=12), cho=("c1", 44), pe=(-14, 16, 0, 0, 0, 0, 0, 0, 0), low=(7, 2), vib=(0, 40, 20)),
    tone("Slide", mem("bones", 0, a=hold(36), level=66, v=16), saw(-1, cut=42, a=dip(54, 84, 40, 28), e=(56, 40, 100, 54, 64, 58, 50, 62, 44, 44), fvel=60, level=84, v=12), cho=("dim", 40)),
    rev=("hall1", 28))

sound("Soft Horns", "Winds & Leads", "from the back of the hall",
    tone("Horns", pul(0, f=-3, pw=12, cut=41, a=(44, 100, 54, 92, 58, 90, 60, 88, 48), e=(44, 48, 100, 58, 74, 60, 60, 62, 54, 48), fvel=60, level=98, v=10), saw(0, f=4, cut=40, a=(46, 100, 54, 92, 58, 90, 60, 88, 48), e=(42, 50, 100, 58, 74, 60, 60, 62, 54, 48), fvel=60, level=90, v=10), cho=("dim", 40), low=(8, 2), vib=(4, 35, 20), l1=("tri", 74, 54, 0)),
    tone("Mutes", mem("bones", 0, a=hold(36), level=48, v=18), mem("reed", 0, a=(46, 90, 54, 80, 58, 76, 60, 74, 46), level=40), cho=("dim", 44)),
    rev=("hall2", 32), bal=60)

sound("Jump Brass", "Winds & Leads", "might as well",
    tone("Stack", saw(0, f=-7, cut=58, a=hold(26, 96, 6), e=(30, 0, 100, 50, 70, 54, 60, 56, 56, 30), level=96, v=6), saw(0, f=7, cut=58, a=hold(26, 96, 6), e=(30, 0, 100, 50, 70, 54, 60, 56, 56, 30), level=96, v=6), cho=("c1", 52), high=(16, 1, 2)),
    tone("Stack 2", saw(1, f=-4, cut=54, a=hold(26, 94, 8), level=82, v=6), saw(-1, f=4, cut=54, a=hold(26, 96, 6), level=86, v=6), cho=("c2", 54)),
    rev=("gate1", 26))

sound("Solo Trumpet", "Winds & Leads", "over the rooftops",
    tone("Trumpet", mem("trumpet", 0, a=hold(26), level=86, v=16), pul(0, pw=54, cut=48, res=5, penv=1, a=(22, 100, 46, 90, 54, 88, 58, 86, 30), e=(44, 24, 100, 48, 76, 54, 66, 58, 60, 34), fvel=60, level=96, v=14), pe=(-8, 12, 0, 0, 0, 0, 0, 0, 0), vib=(10, 45, 24), l1=("tri", 78, 56, 1), high=(13, 3, 3)),
    tone("Air", saw(0, f=3, cut=44, a=(26, 100, 46, 88, 54, 86, 58, 84, 30), e=(46, 28, 100, 48, 70, 54, 60, 58, 54, 34), fvel=60, level=76, v=14), mem("breath", 1, a=dip(44, 10, 20, 0), level=34), vib=(10, 45, 24), l1=("tri", 78, 56, 1), cho=("dim", 24)),
    rev=("hall1", 32), mode=5, porta=16)

sound("Bones Choir", "Winds & Leads", "slides down, bells up",
    tone("Bones", mem("bones", 0, f=-3, a=hold(30), level=88, v=16), saw(0, f=-6, cut=42, res=3, a=dip(52, 88, 36, 22), e=(50, 34, 100, 52, 70, 56, 58, 60, 52, 40), fvel=60, level=96, v=12), cho=("dim", 36), low=(8, 3), vib=(0, 40, 20)),
    tone("Bass Bone", mem("bones", -1, f=4, a=hold(30), level=74, v=16), saw(-1, f=5, cut=43, a=dip(52, 88, 36, 24), e=(48, 36, 100, 52, 66, 56, 54, 60, 48, 40), fvel=60, level=88, v=12), cho=("dim", 36)),
    rev=("room4", 28))

sound("Night Section", "Winds & Leads", "two saxes, two trumpets, one taxi",
    tone("Saxes", mem("sax2", 0, f=-4, a=dip(50, 86, 26, 8), level=88, v=16), mem("sax1", 0, f=5, a=dip(50, 84, 26, 10), level=78, v=16), cho=("dim", 30), vib=(0, 40, 20), low=(8, 2)),
    tone("Trumpets", mem("trumpet", 0, a=hold(24), level=78, v=18), saw(0, f=4, cut=47, res=4, penv=1, a=dip(50, 80, 26, 6), e=(58, 14, 100, 46, 66, 54, 52, 58, 46, 32), fvel=60, level=88, v=16), pe=(-10, 12, 0, 0, 0, 0, 0, 0, 0), cho=("dim", 30), vib=(0, 40, 20)),
    rev=("room2", 26))

sound("Tenor Smoke", "Winds & Leads", "last set, second chorus",
    tone("Reed", mem("sax2", 0, a=(20, 100, 46, 92, 54, 90, 58, 88, 30), level=96, v=16, aat=9), mem("breath", 0, a=dip(46, 30, 24, 0), level=48, v=10), vib=(11, 45, 24), l1=("tri", 76, 56, 1), low=(9, 2)),
    tone("Smoke", mem("sax1", 0, f=3, a=(24, 100, 46, 88, 54, 86, 58, 84, 30), level=78, v=12), pul(0, pw=66, cut=45, res=6, penv=1, a=(24, 100, 46, 88, 54, 86, 58, 84, 30), e=(40, 26, 100, 48, 70, 54, 60, 58, 54, 34), fvel=60, level=70, v=14), pe=(-16, 18, 0, 0, 0, 0, 0, 0, 0), vib=(11, 45, 24), l1=("tri", 76, 56, 1), cho=("dim", 24)),
    rev=("room4", 30), mode=5, porta=22)

sound("Concert Flute", "Winds & Leads", "silver, and a little proud of it",
    tone("Flute", mem("flutelo", 0, a=hold(26), level=92, v=14), pul(0, pw=0, cut=42, a=(24, 100, 46, 94, 54, 92, 58, 92, 32), e=(26, 26, 100, 50, 70, 54, 60, 58, 56, 34), fvel=60, level=96, v=10, alfo=2, aldep=20), vib=(8, 45, 20), l1=("tri", 78, 54, 1), l2=("tri", 78, 54, 1)),
    tone("Head Joint", mem("flutehi", 0, a=hold(26), level=54, v=14), mem("breath", 1, a=dip(46, 34, 26, 0), level=40), vib=(8, 45, 20), l1=("tri", 78, 54, 1), cho=("dim", 24)),
    rev=("hall1", 34), bal=60)

sound("Andes Pipes", "Winds & Leads", "very high, very thin air",
    tone("Pipes", mem("breath", 0, a=dip(48, 44, 28, 0), level=74, v=14), pul(0, pw=0, cut=41, penv=1, a=(16, 100, 44, 88, 52, 84, 56, 82, 34), e=(30, 10, 100, 44, 60, 50, 50, 54, 46, 34), level=96, v=10), pe=(-10, 16, 0, 0, 0, 0, 0, 0, 0), vib=(9, 45, 20), l1=("tri", 76, 50, 1), cho=("c1", 34), bal=56),
    tone("Llama", mem("flutelo", 0, a=hold(26), level=70, v=14), mem("noise", 0, coarse=64, kf=9, a=(10, 74, 46, 50, 52, 40, 56, 36, 34), level=34), cho=("dim", 36), vib=(9, 45, 20), l1=("tri", 76, 50, 1)),
    rev=("hall2", 40))

sound("Ocarina Boy", "Winds & Leads", "the tune that opens the door",
    tone("Clay", mem("bamboo", 0, a=hold(24), level=62, v=12), pul(0, pw=0, cut=39, a=(20, 100, 44, 96, 54, 94, 58, 94, 30), level=98, v=8), vib=(9, 45, 20), l1=("tri", 77, 52, 1), cho=("dim", 26)),
    tone("Hole", pul(0, 12, pw=0, cut=38, a=(20, 100, 44, 90, 54, 88, 58, 86, 28), level=52), mem("breath", 0, a=dip(44, 24, 24, 0), level=44), vib=(9, 45, 20), l1=("tri", 77, 52, 1)),
    rev=("hall1", 34), bal=60)

sound("Clarinet Night", "Winds & Leads", "odd harmonics, even temper",
    tone("Clarinet", mem("clarinet", 0, a=hold(28), level=92, v=14), pul(0, pw=0, cut=48, res=2, a=(26, 100, 46, 94, 54, 92, 58, 92, 32), e=(30, 28, 100, 50, 74, 54, 66, 58, 60, 36), fvel=70, level=94, v=10), vib=(5, 45, 20), l1=("tri", 74, 58, 1)),
    tone("Night", pul(0, f=4, pw=0, cut=44, a=(28, 100, 46, 92, 54, 90, 58, 90, 32), level=74), mem("breath", 0, a=dip(46, 20, 26, 0), level=34), cho=("dim", 30), low=(9, 2)),
    rev=("room4", 30), bal=58)

sound("Harmonica Road", "Winds & Leads", "dust included",
    tone("Harp", mem("reed", 1, a=(20, 100, 44, 94, 54, 92, 58, 90, 28), level=92, v=14, aat=9), mem("violinloop", 0, f=5, a=(24, 100, 44, 92, 54, 90, 58, 88, 28), level=74, v=12), vib=(9, 50, 20), l1=("tri", 79, 48, 1), high=(13, 2, 4)),
    tone("Hands", pul(0, pw=76, cut=52, res=8, penv=1, flfo=0, fldep=16, a=(24, 100, 44, 88, 54, 86, 58, 86, 28), level=74, v=14), mem("breath", 1, a=dip(44, 20, 24, 0), level=36), pe=(-12, 18, 0, 0, 0, 0, 0, 0, 0), vib=(9, 50, 20), l1=("tri", 79, 48, 1), cho=("dim", 26)),
    rev=("room3", 26), bal=58)

sound("Pressure Lead", "Winds & Leads", "lean on the key and it answers",
    tone("Lead", saw(0, f=-5, cut=50, res=8, a=hold(28, 98, 4), e=(30, 0, 100, 50, 70, 54, 60, 58, 56, 34), fat=11, level=96, v=8), pul(0, f=5, pw=50, cut=50, res=8, a=hold(28, 98, 4), e=(30, 0, 100, 50, 70, 54, 60, 58, 56, 34), fat=11, level=92, v=8), vib=(3, 50, 40), l1=("tri", 78, 54, 1), cho=("c1", 38)),
    tone("Lean", saw(-1, cut=46, fat=11, a=hold(28, 98, 4), level=78), saw(1, f=3, cut=46, fat=12, a=hold(28, 98, 6), level=62), vib=(3, 50, 40), l1=("tri", 78, 54, 1), cho=("c2", 40)),
    rev=("echo248", 24), mode=5, porta=34)

sound("Square Lead", "Winds & Leads", "hollow, friendly, slightly smug",
    tone("Square", pul(0, f=-3, pw=0, cut=54, res=5, a=hold(24, 96, 4), e=(26, 0, 100, 46, 60, 50, 50, 54, 46, 30), fvel=40, level=96, v=8), pul(0, f=4, pw=8, cut=52, res=5, a=hold(24, 96, 4), level=88, v=8), vib=(6, 50, 24), l1=("tri", 78, 54, 1), cho=("c1", 36)),
    tone("Smug", pul(-1, pw=0, cut=48, a=hold(24, 96, 4), level=72), mem("bamboo", 1, a=hold(24), level=36, v=16), vib=(6, 50, 24), l1=("tri", 78, 54, 1), cho=("dim", 30)),
    rev=("echo248", 22), mode=5, porta=30, bal=57)

sound("Ring Lead", "Winds & Leads", "two oscillators in a small argument",
    tone("Argument", saw(0, cut=56, res=6, a=hold(26, 96, 2), level=92, v=10), pul(0, 7, f=4, pw=30, cut=54, a=hold(26, 96, 2), level=92, v=10), ring=True, bal=58, vib=(6, 50, 24), l1=("tri", 78, 52, 1), cho=("c1", 36)),
    tone("Agreement", saw(0, f=5, cut=50, res=10, a=hold(26, 96, 2), e=(40, 0, 100, 48, 60, 52, 40, 56, 34, 32), fvel=40, level=90, v=10), pul(-1, pw=40, cut=48, a=hold(26, 96, 2), level=74), vib=(6, 50, 24), l1=("tri", 78, 52, 1), cho=("fb", 40)),
    rev=("echo248", 24), mode=5, porta=32)

sound("Whistle Blower", "Winds & Leads", "knows something, says it in a high voice",
    tone("Whistle", pul(1, pw=0, cut=38, penv=1, a=(14, 100, 44, 94, 54, 92, 58, 92, 26), level=98, v=6), mem("noise", 0, coarse=70, kf=9, a=(6, 60, 40, 34, 48, 28, 56, 26, 24), level=30), pe=(-9, 14, 0, 0, 0, 0, 0, 0, 0), vib=(9, 50, 20), l1=("tri", 77, 50, 1)),
    tone("Teeth", mem("steam", 1, a=hold(20), level=40, v=12), pul(2, pw=0, cut=38, a=(18, 90, 44, 80, 54, 78, 58, 76, 24), level=44), vib=(9, 50, 20), l1=("tri", 77, 50, 1), cho=("dim", 30)),
    rev=("hall1", 36), mode=5, porta=26, bal=60)

# ================================================================================================ basses, guitars, plucks

sound("Slap Street", "Plucks", "thumb on the left, pop on the right",
    tone("Thumb", mem("pop", 0, a=hold(18), level=98, v=20), mem("ebass1", 0, a=piano(68, 18), level=90, v=16), cho=("dim", 22), low=(5, 3)),
    tone("Pop", mem("pickbass", 0, a=hold(18), level=66, v=10), pul(0, pw=44, cut=44, res=6, a=piano(66, 18), e=(76, 0, 100, 40, 40, 46, 10, 50, 0, 20), fvel=80, level=84, v=16), high=(14, 2, 4)),
    rev=("room1", 10), bass=True)

sound("Fretless Moon", "Plucks", "no frets, no hurry",
    tone("Neck", mem("abass", 0, penv=1, a=(12, 100, 66, 78, 72, 50, 74, 20, 26), level=98, v=14), pul(0, pw=0, cut=40, res=8, penv=1, a=(14, 100, 66, 78, 72, 50, 74, 20, 26), e=(50, 22, 100, 56, 50, 62, 26, 66, 14, 30), fvel=60, level=92, v=12), pe=(-14, 20, 0, 0, 0, 0, 0, 0, 0), vib=(7, 45, 20), l1=("tri", 74, 52, 1), cho=("c1", 40), low=(6, 2)),
    tone("Moon", mem("thump", 0, a=hold(20), level=50, v=16), saw(0, f=4, cut=40, res=12, a=(16, 100, 64, 70, 70, 40, 72, 10, 26), e=(44, 26, 100, 52, 40, 58, 10, 60, 0, 30), fvel=60, level=74, v=14), vib=(7, 45, 20), l1=("tri", 74, 52, 1), cho=("c2", 40)),
    rev=("room4", 18), bass=True)

sound("Pick Bass 86", "Plucks", "eighth notes until the sun comes up",
    tone("Pick", mem("pickbass", 0, a=hold(18), level=100, v=18), mem("ebass2", 0, a=piano(70, 18), level=88, v=14), low=(5, 2), high=(12, 2, 3)),
    tone("Amp", pul(0, pw=30, cut=46, res=4, a=piano(68, 18), e=(60, 0, 100, 44, 40, 50, 12, 54, 0, 20), fvel=60, level=82, v=14), mem("ebass3", 0, f=4, a=piano(70, 18), level=72, v=12), cho=("dim", 30)),
    rev=("room1", 10), bass=True)

sound("Synth Bass One", "Plucks", "the drum machine's best friend",
    tone("Low End", saw(0, f=-4, cut=38, res=12, a=hold(18, 92), e=(84, 0, 100, 48, 40, 52, 10, 54, 0, 20), fvel=60, level=100, v=10), saw(0, f=5, cut=38, res=12, a=hold(18, 92), e=(84, 0, 100, 48, 40, 52, 10, 54, 0, 20), fvel=60, level=100, v=10), low=(4, 4), cho=("dim", 18)),
    tone("Sub", pul(0, pw=0, cut=39, a=hold(18, 96), level=92), pul(-1, pw=20, cut=42, a=hold(18, 90), level=78), low=(4, 2)),
    rev=("room1", 6), bass=True)

sound("Rubber Bass", "Plucks", "bounces off the kick",
    tone("Rubber", pul(0, pw=36, cut=37, res=20, a=piano(64, 18, 30), e=(90, 0, 100, 38, 30, 42, 0, 44, 0, 20), fvel=70, level=100, v=12), saw(0, f=5, cut=37, res=16, a=piano(64, 18, 30), e=(80, 0, 100, 40, 30, 44, 0, 46, 0, 20), fvel=70, level=88, v=12), low=(5, 3)),
    tone("Bounce", mem("thump", 0, a=hold(16), level=62, v=20), pul(0, pw=0, cut=39, a=piano(68, 18, 40), level=84), cho=("dim", 22)),
    rev=("room1", 8), bass=True)

sound("Acid Ghost", "Plucks", "a silver box dreaming of a bigger one",
    tone("Ghost", saw(0, cut=38, res=30, a=hold(16, 90), e=(100, 0, 100, 50, 40, 54, 12, 56, 4, 20), fvel=100, level=98, v=14), pul(0, f=3, pw=0, cut=38, res=28, a=hold(16, 90), e=(92, 0, 100, 48, 36, 52, 8, 54, 0, 20), fvel=100, level=80, v=14), low=(5, 3)),
    tone("Sheet", saw(1, f=-4, cut=40, res=24, a=hold(16, 80), e=(80, 0, 100, 46, 40, 50, 0, 52, 0, 20), fvel=100, level=62, v=20), pul(-1, pw=0, cut=40, a=hold(16, 94), level=84), cho=("fl2", 30)),
    rev=("echo248", 14), mode=5, porta=26, bass=True)

sound("Upright Walk", "Plucks", "four to the bar, hat on",
    tone("Gut", mem("upright", 0, a=hold(20), level=100, v=18), pul(0, pw=10, cut=39, a=piano(64, 20), e=(50, 0, 100, 40, 40, 48, 0, 52, 0, 24), fvel=50, level=88, v=14), low=(6, 2)),
    tone("Wood", mem("thump", 0, a=hold(20), level=54, v=20), mem("abass", 0, f=4, a=piano(66, 20), level=74, v=14), cho=("dim", 22)),
    rev=("room2", 16), bass=True)

sound("Digital Bass", "Plucks", "a ruler on the edge of a very expensive desk",
    tone("Ruler", pul(0, pw=70, cut=46, res=6, a=piano(64, 18), e=(80, 0, 100, 38, 44, 44, 14, 48, 0, 20), fvel=80, level=94, v=16), pul(1, 0, f=2, pw=20, cut=48, a=piano(58, 18), e=(70, 0, 100, 34, 40, 40, 0, 44, 0, 20), fvel=80, level=84, v=22), ring=True, bal=54, low=(5, 3)),
    tone("Desk", mem("clavi", 0, a=piano(62, 18), level=78, v=18), pul(0, pw=0, cut=39, a=piano(68, 18), level=92, v=8), cho=("dim", 24)),
    rev=("room1", 10), bass=True)

sound("Jazz Guitar Duo", "Plucks", "two hollow bodies, one full glass",
    tone("Hollow", mem("nylon", 0, a=perc(56, 34), level=78, v=16), pul(0, pw=24, cut=41, a=perc(64, 34), e=(56, 0, 100, 44, 40, 50, 8, 52, 0, 34), fvel=50, level=96, v=14), low=(9, 3), cho=("dim", 26)),
    tone("Octave", pul(-1, f=3, pw=20, cut=41, a=perc(64, 34), e=(54, 0, 100, 44, 40, 50, 8, 52, 0, 34), fvel=50, level=84, v=14), mem("thump", 1, a=hold(24), level=46, v=20), cho=("c1", 30)),
    rev=("room4", 22))

sound("Clean Chorus Gtr", "Plucks", "single coils in the rain",
    tone("Neck", mem("guitar2", 0, a=hold(36), level=94, v=20), mem("gtrloop", 0, a=piano(68, 40), level=90, v=14), cho=("c1", 62), high=(14, 1, 2)),
    tone("Bridge", mem("steel", 0, a=hold(36), level=62, v=18), pul(0, pw=60, cut=48, a=piano(66, 40), e=(56, 0, 100, 48, 44, 54, 14, 56, 0, 38), fvel=60, level=74, v=16), cho=("c2", 60)),
    rev=("echo248", 26))

sound("Muted Funk", "Plucks", "right hand does the talking",
    tone("Palm", mem("guitar1", 0, a=perc(36, 16), level=96, v=20), pul(0, pw=44, cut=44, a=perc(40, 16), e=(60, 0, 100, 32, 40, 36, 0, 38, 0, 18), fvel=60, level=84, v=18), cho=("dim", 34)),
    tone("Pick", mem("pick", 0, a=perc(34, 16), level=70, v=22), mem("gtrloop", 0, f=4, a=perc(40, 16), level=70, v=16), cho=("fl2", 26)),
    rev=("room2", 16))

sound("Dirty Power", "Plucks", "one finger, one stack, no neighbours",
    tone("Stack", mem("dirt", 0, a=hold(24), level=90, v=10), saw(0, f=-4, cut=52, res=10, a=(4, 100, 50, 92, 60, 88, 66, 84, 28), level=94, v=6), high=(13, 3, 5), low=(8, 3), cho=("dim", 30), vib=(4, 45, 20), l1=("tri", 77, 56, 1)),
    tone("Fifth", saw(0, 7, f=3, cut=50, res=10, a=(4, 100, 50, 92, 60, 88, 66, 84, 28), level=88, v=6), saw(-1, f=5, cut=50, res=8, a=(4, 100, 50, 92, 60, 88, 66, 84, 28), level=88, v=6), high=(13, 3, 5), cho=("fb", 40), vib=(4, 45, 20), l1=("tri", 77, 56, 1)),
    rev=("room4", 22))

sound("Koto Garden", "Plucks", "raked gravel, thirteen strings",
    tone("Koto", mem("pluck", 0, a=hold(40), level=100, v=20), pul(0, pw=62, cut=45, penv=1, a=perc(58, 40), e=(66, 0, 100, 42, 40, 48, 6, 50, 0, 38), fvel=60, level=86, v=16), pe=(7, 14, 0, 0, 0, 0, 0, 0, 0), cho=("dim", 26), vib=(0, 45, 40)),
    tone("Gravel", mem("harpsi", 1, a=perc(48, 36), level=44, v=20), mem("harp", 0, a=perc(54, 40), level=58, v=18), cho=("c1", 34)),
    rev=("hall1", 30))

sound("Sitar Haze", "Plucks", "the drone was here before you",
    tone("String", mem("pluck", 0, a=hold(44), level=88, v=18), saw(0, cut=48, res=22, flfo=4, fldep=26, a=perc(68, 46), e=(60, 0, 100, 56, 60, 62, 30, 64, 10, 44), fvel=50, level=88, v=12), high=(15, 3, 5), l3=("tri", 62, 0, 1), vib=(0, 50, 40)),
    tone("Drone", saw(-1, 7, f=4, cut=42, res=20, a=(30, 90, 70, 80, 72, 70, 72, 50, 56), level=66), saw(-1, f=-4, cut=42, res=20, a=(30, 90, 70, 80, 72, 70, 72, 50, 56), level=72), cho=("fl1", 44, 30, 50)),
    rev=("hall2", 30), bal=58)

sound("Nylon Duet", "Plucks", "one plays, one listens",
    tone("One", mem("nylon", 0, a=hold(36), level=100, v=20), pul(0, pw=26, cut=42, a=perc(60, 38), e=(54, 0, 100, 44, 40, 50, 6, 52, 0, 38), fvel=50, level=86, v=14), low=(9, 2)),
    tone("Two", mem("steel", 1, a=perc(50, 36), level=52, v=20), mem("harp", 0, a=perc(54, 40), level=44, v=18), cho=("c1", 40)),
    rev=("room4", 26), bal=59)

sound("Harp Angel", "Plucks", "has practised for several centuries",
    tone("Harp", mem("harp", 0, a=perc(66, 58), level=100, v=20), pul(0, pw=0, cut=40, a=perc(64, 56), e=(44, 0, 100, 44, 30, 48, 0, 50, 0, 40), fvel=50, level=90, v=12), cho=("dim", 26)),
    tone("Wings", mem("spec2", 0, a=perc(54, 54), level=42, v=22), mem("ooh", 1, a=swell(68, 62), level=58), cho=("c1", 56)),
    rev=("hall3", 42), bal=60)

# ================================================================================================ things that move, and places

sound("Revolution Works", "Motion", "a factory that has learned to dance",
    tone("Presses", mem("run23", 0, kf=6, lfo=0, a=hold(36), level=88), mem("run22", -1, kf=6, lfo=0, a=hold(36), level=66), cho=("c2", 44)),
    tone("Steam", mem("noise", 0, coarse=30, kf=3, a=hold(40, 80), level=46, alfo=4, aldep=90), saw(-1, cut=40, res=18, flfo=4, fldep=60, a=hold(40), level=84), cho=("c1", 40), l3=("sq", 74, 0, 1), low=(5, 4)),
    rev=("metal", 30))

sound("Skitter Machine", "Motion", "insects with a union",
    tone("Legs", mem("run19", 1, kf=6, lfo=0, a=hold(34), level=84), mem("run19", 0, kf=6, f=6, lfo=0, a=hold(34), level=78), cho=("fl2", 44)),
    tone("Union", pul(-1, pw=50, cut=42, res=16, a=hold(40), e=(50, 60, 100, 66, 40, 66, 60, 66, 40, 50), level=88), mem("spec3", -2, a=pad(50, 56), level=44), cho=("c1", 54), low=(5, 3)),
    rev=("room4", 26))

sound("Detective Groove", "Motion", "the lift, the corridor, room 41",
    tone("Corridor", mem("run18", 0, kf=6, lfo=0, a=hold(30), level=82), mem("run9", 0, kf=6, lfo=0, a=hold(30), level=48), cho=("c1", 34)),
    tone("Room 41", mem("abass", -1, a=hold(34), level=90), saw(0, 3, f=4, cut=42, a=pad(60, 60), level=62), cho=("c2", 50), low=(6, 3)),
    rev=("room3", 26))

sound("Village Session", "Motion", "everybody brought something to hit",
    tone("Circle", mem("run22", 0, kf=6, lfo=0, a=hold(36), level=88), mem("marimba", 0, a=hold(36), level=60, v=18), cho=("c1", 34)),
    tone("Drone", mem("bamboo", 0, a=hold(36), level=48, v=14), saw(-1, cut=42, res=10, flfo=4, fldep=36, a=pad(50, 56), level=80), cho=("c2", 48), l3=("tri", 50, 0, 0)),
    rev=("hall1", 32))

sound("Intruder", "Motion", "do not hold for too long",
    tone("Steps", mem("run21", -1, kf=5, lfo=3, penv=1, a=pad(54, 66), level=66), mem("spec7", -3, a=pad(60, 68), level=54), cho=("fl1", 58, 24, 70), pe=(10, 46, -8, 46, 6, 46, 0, 40, -20)),
    tone("Breath", mem("noise", 0, coarse=12, kf=3, a=pad(66, 70), level=46, alfo=4, aldep=70), pul(-2, 1, pw=60, cut=40, res=20, flfo=5, fldep=60, a=pad(58, 68), level=88), cho=("c2", 54), l3=("tri", 30, 0, 0), low=(3, 5)),
    rev=("twisted", 40))

sound("Nightmare Door", "Motion", "it was open when I got here",
    tone("Hinge", saw(-1, f=0, cut=38, res=28, penv=1, a=pad(58, 68), e=(84, 86, 100, 78, 20, 78, 90, 78, 30, 68), level=90), pul(0, 6, f=10, pw=70, cut=40, res=24, penv=2, a=pad(62, 68), level=80), ring=True, pe=(-20, 48, 12, 48, -16, 48, 4, 46, -40), cho=("fl1", 60, 22, 80)),
    tone("Hall", mem("male2", -2, penv=1, a=pad(64, 70), level=84), mem("run16", -2, a=pad(66, 70), level=50), pe=(8, 48, -6, 48, 10, 48, 0, 46, -30), cho=("c2", 60)),
    rev=("cave", 50))

sound("Rain on Tin", "Motion", "a roof in November",
    tone("Tin", mem("run10", 1, kf=5, lfo=0, a=hold(50, 90), level=100), mem("chink", 0, a=perc(44, 44), level=96, v=16), cho=("c2", 60), l3=("rnd", 78, 0, 0)),
    tone("Rain", mem("noise", 0, coarse=54, kf=3, a=pad(56, 66), level=80), pul(1, pw=0, cut=38, a=perc(56, 54), level=92, v=14), cho=("c1", 58), l3=("rnd", 84, 0, 0)),
    rev=("room4", 38))

sound("Helicopter Dream", "Motion", "circling since 1979",
    tone("Blades", mem("noise", 0, coarse=18, kf=3, a=pad(58, 66), level=74, alfo=4, aldep=100), saw(-2, cut=42, res=10, a=pad(58, 66), level=86, alfo=4, aldep=84), cho=("fl1", 50, 24, 60), l3=("saw", 80, 0, 0), low=(3, 5)),
    tone("Dream", mem("ooh", 0, a=pad(70, 70), level=74), pul(0, f=5, pw=40, pw_lfo=2, pw_depth=40, cut=42, a=pad(70, 70), level=74), cho=("c1", 60), l2=("tri", 40, 0, 0)),
    rev=("space", 40))

sound("Space Station", "Motion", "everything is normal, repeats the computer",
    tone("Computer", pul(1, pw=0, cut=44, res=16, flfo=4, fldep=90, lfo=0, a=hold(46, 70), level=64, alfo=4, aldep=50), pul(0, pw=40, cut=42, res=18, flfo=5, fldep=80, a=hold(46, 80), level=72), cho=("c2", 50), l3=("rnd", 74, 0, 0)),
    tone("Hum", saw(-1, f=-6, cut=41, a=pad(56, 66), level=90), saw(-1, f=7, cut=41, a=pad(58, 66), level=90), cho=("c1", 58), low=(4, 4)),
    rev=("cross252", 34))

sound("Alien Radio", "Motion", "reception is better near the window",
    tone("Dial", pul(0, pw=50, cut=48, res=22, flfo=4, fldep=80, penv=1, a=pad(46, 60), level=84), pul(1, 5, f=20, pw=20, cut=46, res=20, flfo=5, fldep=80, a=pad(48, 60), level=80), ring=True, pe=(30, 40, -20, 42, 14, 40, 0, 40, 40), cho=("fb", 60, 60, 80), l3=("rnd", 66, 0, 0), vib=(40, 40, 0), l1=("rnd", 80, 0, 0)),
    tone("Static", mem("run24", 0, kf=4, a=pad(50, 60), level=48), mem("noise", 0, coarse=60, kf=3, a=pad(50, 60), level=34, alfo=4, aldep=90), cho=("c2", 60), l3=("sq", 82, 0, 0)),
    rev=("metal", 36))

sound("Train to Nowhere", "Motion", "second class, window seat",
    tone("Rails", mem("run11", -1, kf=5, lfo=0, a=pad(46, 62), level=78), mem("run13", 0, kf=5, lfo=0, a=pad(46, 62), level=46), cho=("c1", 44)),
    tone("Window", saw(0, f=-6, cut=42, a=pad(62, 66), level=84), saw(0, 7, f=6, cut=41, a=pad(64, 66), level=76), cho=("c2", 58), low=(6, 4)),
    rev=("hall2", 34))

sound("Ocean Sigh", "Motion", "takes its time, being an ocean",
    tone("Wave", mem("noise", 0, coarse=34, kf=3, a=pad(70, 72), level=70, alfo=4, aldep=96), mem("noise", 0, coarse=14, kf=3, a=pad(70, 72), level=70, alfo=5, aldep=96), cho=("c2", 66), l3=("tri", 14, 0, 1)),
    tone("Gull", mem("ooh", 1, a=pad(74, 72), level=60, alfo=4, aldep=60), saw(-1, cut=39, a=pad(66, 72), level=82), cho=("c1", 60), l3=("tri", 14, 0, 1), low=(5, 3)),
    rev=("hall3", 40))

sound("Echo Lattice", "Motion", "play one note, get a neighbourhood",
    tone("Node", mem("kalimba", 0, a=perc(48, 40), level=80, v=18), pul(0, pw=30, cut=43, res=10, a=perc(48, 40), e=(70, 0, 100, 36, 40, 40, 0, 42, 0, 36), fvel=60, level=92, v=14), cho=("dim", 34)),
    tone("Edge", mem("vibes", 0, a=perc(50, 42), level=62, v=18), pul(0, 12, f=6, pw=50, cut=43, res=12, a=perc(44, 40), e=(66, 0, 100, 34, 36, 38, 0, 40, 0, 34), fvel=60, level=82, v=16), cho=("c2", 50)),
    rev=("cross149", 42), chase=2, chase_lv=76, chase_t=29)

sound("Bass n Keys", "Motion", "left hand walks, right hand sings",
    tone("Keys", mem("ep2", 0, a=piano(72, 38), level=96, v=20), pul(0, pw=0, cut=39, a=piano(74, 38), level=84, v=10), cho=("c1", 52), high=(16, 1, 2)),
    tone("Bass", mem("pop", 0, a=hold(18), level=84, v=16), mem("ebass1", 0, a=piano(68, 18), level=98, v=14), low=(5, 3)),
    rev=("room4", 20), mode=2, split=24)

sound("Bass n Strings", "Motion", "a whole ballad under two hands",
    tone("Strings", saw(0, f=-5, cut=50, a=pad(48, 54), level=94), saw(0, f=5, cut=50, a=pad(50, 54), level=94), cho=("c1", 58), vib=(5, 30, 0), l1=("tri", 74, 50, 0)),
    tone("Bass", mem("abass", 0, a=piano(74, 22, 40), level=100, v=14), pul(-1, pw=10, cut=39, a=piano(70, 22, 30), level=86, v=12), low=(6, 2)),
    rev=("hall1", 28), mode=2, split=24)

sound("The Long Goodbye", "Motion", "press once, leave the room",
    tone("Long", saw(0, f=-6, cut=42, res=6, a=pad(60, 78), e=(50, 74, 100, 74, 60, 74, 40, 74, 30, 80), level=94), mem("spec2", -1, a=(60, 86, 72, 72, 76, 56, 78, 40, 78), level=54), cho=("c1", 58), low=(6, 4)),
    tone("Goodbye", mem("bells", 0, a=perc(74, 74), level=70, v=16), mem("aah", 0, a=pad(68, 78), level=76), cho=("c2", 60), vib=(6, 30, 0), l1=("tri", 72, 50, 0)),
    rev=("space", 50))
