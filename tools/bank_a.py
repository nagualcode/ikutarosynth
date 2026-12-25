"""The first sixty-four sounds: the famous ones and their relatives, keys, bells, strings."""

from sounds import dip, hold, mem, pad, perc, piano, pul, saw, sound, swell, tone

# ================================================================================================ icons: sounds one has heard on records

sound("Glass Kingdom", "Icons", "a soft bed under breaking glass; every ballad of 1987 begins here",
    tone("Kingdom", saw(0, f=-4, cut=47, res=4, a=(48, 100, 60, 95, 60, 88, 60, 84, 62), e=(30, 44, 100, 62, 62, 62, 46, 62, 40, 60), level=94),
        saw(0, f=5, cut=46, res=4, a=(50, 100, 60, 95, 60, 88, 60, 84, 62), e=(30, 46, 100, 62, 62, 62, 46, 62, 40, 60), level=94), cho=("c1", 52), low=(6, 5), vib=(0, 40, 20)),
    tone("Shards", mem("bells", 1, a=(0, 100, 68, 72, 72, 42, 74, 0, 58), level=100, v=14), mem("spec2", 0, a=(0, 96, 70, 74, 74, 52, 78, 34, 62), level=80, v=16), cho=("c2", 34)),
    rev=("hall2", 34), bal=56)

sound("Machine Rain Dance", "Icons", "hold a low note: the machines dance by themselves",
    tone("Sequins", mem("harpsi", 0, a=perc(64, 50), level=78, v=16), pul(-1, pw=24, cut=43, res=8, a=dip(66, 72, 58), e=(46, 0, 100, 58, 52, 62, 30, 64, 22, 52), level=92, v=10), cho=("c2", 58), low=(5, 4), vib=(0, 30, 0)),
    tone("Skitter", mem("run19", 0, kf=6, lfo=0, a=hold(38), level=86), mem("spec4", -1, a=(40, 90, 66, 80, 66, 70, 66, 62, 58), level=60), cho=("c1", 64)),
    rev=("hall1", 30), bal=52)

sound("Sail Away Pizz", "Icons", "a harbour of plucked strings, turned up to the Orinoco",
    tone("Pluckline", mem("pizz", 0, a=hold(30), level=100, v=16), pul(0, pw=10, cut=46, a=perc(48, 44), e=(48, 0, 100, 42, 40, 46, 10, 48, 0, 40), level=84, v=14), cho=("c1", 30), bal=42),
    tone("Hull Bell", mem("agogo", 0, a=perc(50, 44), level=62, v=12), mem("pizz", 1, a=hold(30), level=74, v=16), cho=("c2", 44), high=(16, 1, 2)),
    rev=("hall3", 42), bal=55)

sound("Say So Stabs", "Icons", "short, wide and gone; play it like a drum",
    tone("Choppers", mem("breath", 0, a=perc(44, 40), level=66, v=14), saw(0, f=-6, cut=50, res=6, a=perc(52, 46), e=(58, 0, 100, 46, 46, 50, 14, 52, 0, 44), level=96, v=14), cho=("c1", 62), low=(6, 3), bal=60),
    tone("Paradise", saw(0, f=7, cut=51, res=4, a=perc(53, 46), e=(54, 0, 100, 46, 46, 50, 14, 52, 0, 44), level=92, v=14), saw(1, f=-3, cut=48, a=perc(50, 46), e=(50, 0, 100, 44, 40, 48, 10, 50, 0, 44), level=78, v=14), cho=("c2", 62)),
    rev=("hall3", 46))

sound("Opening Credits", "Icons", "the curtain, a fifth, and the longest filter in town",
    tone("Curtain", pul(0, f=-3, pw=82, cut=40, res=6, a=pad(66, 70), e=(66, 84, 100, 72, 66, 70, 50, 70, 46, 66), level=94), pul(0, f=4, pw=80, cut=40, res=6, a=pad(66, 70), e=(66, 85, 100, 72, 66, 70, 50, 70, 46, 66), level=92), cho=("c1", 50), low=(8, 3), vib=(5, 30, 0), l1=("tri", 70, 60, 1)),
    tone("Bright 5th", pul(-1, pw=74, cut=42, res=4, a=pad(62, 68), e=(52, 80, 100, 72, 72, 72, 60, 72, 54, 66), level=90), pul(0, 7, f=2, pw=78, cut=39, res=8, a=pad(70, 68), e=(64, 88, 100, 74, 64, 72, 50, 72, 44, 66), level=84), cho=("c2", 46)),
    rev=("hall3", 56))

sound("Violet Pulse", "Icons", "a pad with a heartbeat, in purple",
    tone("Pulse", pul(0, f=-3, pw=36, pw_lfo=2, pw_depth=36, cut=50, res=10, flfo=4, fldep=54, a=pad(52, 60), e=(20, 60, 100, 64, 70, 64, 50, 64, 50, 60), level=92, alfo=4, aldep=36),
        saw(0, f=5, cut=49, res=8, flfo=4, fldep=54, a=pad(52, 60), e=(20, 60, 100, 64, 70, 64, 50, 64, 50, 60), level=90, alfo=4, aldep=36), cho=("c1", 50), l2=("tri", 42, 0, 0), l3=("sq", 74, 0, 1)),
    tone("Violet", saw(-1, f=0, cut=44, a=pad(62, 66), level=86), mem("ooh", 1, a=pad(64, 66), level=78), cho=("c2", 46), low=(7, 3), vib=(5, 30, 0), l1=("tri", 72, 50, 0)),
    rev=("hall2", 40))

sound("Mirror Glance", "Icons", "strike, and a second later the room answers",
    tone("Glance", mem("ep2", 0, a=piano(68, 44), level=94, v=16), mem("bells", 1, a=perc(62, 50), level=64, v=20), cho=("c1", 42), low=(7, 2)),
    tone("Answer", saw(0, f=-5, cut=46, a=swell(72, 64), e=(28, 74, 100, 66, 70, 66, 50, 66, 50, 62), level=84), saw(0, f=5, cut=45, a=swell(74, 64), e=(28, 76, 100, 66, 70, 66, 50, 66, 50, 62), level=84), cho=("c2", 56), vib=(6, 30, 0), l1=("tri", 74, 60, 0)),
    rev=("hall2", 40), bal=56)

sound("Two Hearts Pad", "Icons", "warm below, silver above, and slow dancing between",
    tone("Below", saw(0, f=-6, cut=45, res=2, a=pad(60, 64), e=(26, 66, 100, 66, 74, 66, 60, 66, 56, 62), level=94), pul(0, f=5, pw=30, pw_lfo=2, pw_depth=30, cut=47, a=pad(58, 64), level=88), cho=("c1", 54), low=(7, 4), l2=("tri", 44, 0, 0)),
    tone("Above", mem("spec1", -1, a=(66, 88, 66, 80, 66, 70, 66, 62, 64), level=62, v=6), mem("ooh", 1, a=pad(62, 64), level=80), cho=("c2", 54), vib=(6, 30, 0), l1=("tri", 73, 50, 0)),
    rev=("hall3", 42), bal=54)

sound("All Right Choir", "Icons", "a choir that never existed, singing a vowel that does not either",
    tone("Singers", pul(0, f=-4, pw=16, cut=48, res=10, a=pad(48, 58), e=(20, 50, 100, 60, 60, 60, 50, 60, 46, 56), level=92), pul(0, f=5, pw=15, cut=49, res=11, a=pad(50, 58), e=(20, 52, 100, 60, 60, 60, 50, 60, 46, 56), level=92), cho=("c1", 54), high=(10, 3, 5), vib=(7, 35, 0), l1=("tri", 76, 40, 0)),
    tone("Halo", mem("spec1", -1, kf=8, a=(52, 88, 62, 80, 64, 72, 64, 66, 58), level=64), mem("spec3", -1, kf=8, a=(54, 88, 62, 80, 64, 72, 64, 64, 58), level=56), cho=("c2", 60)),
    rev=("hall2", 38), bal=58)

sound("Heart Horns 87", "Icons", "tell them with stabs: tight, tuned and slightly rude",
    tone("Section", mem("bones", 0, a=hold(24), level=92, v=14), saw(0, f=-3, cut=48, res=3, penv=1, a=dip(50, 80, 30), e=(64, 22, 100, 46, 66, 56, 52, 60, 46, 36), fvel=40, level=96, v=16), cho=("dim", 26), high=(14, 1, 3), pe=(-12, 14, 0, 0, 0, 0, 0, 0, 0), vib=(0, 35, 20)),
    tone("Trumpets", mem("trumpet", 0, a=hold(24), level=84, v=16), saw(0, f=4, cut=50, res=3, penv=1, a=dip(50, 78, 30), e=(62, 18, 100, 46, 62, 56, 50, 60, 44, 36), fvel=40, level=92, v=16), cho=("dim", 26), pe=(-8, 10, 0, 0, 0, 0, 0, 0, 0), vib=(0, 35, 20)),
    rev=("room2", 26))

sound("Final Glass", "Icons", "somewhere no choir has gone before",
    tone("Voices", mem("aah", 0, a=pad(58, 64), level=82), mem("male1", 1, a=pad(60, 64), level=74), cho=("c1", 60), vib=(8, 35, 0), l1=("tri", 72, 40, 0), high=(16, 1, 2)),
    tone("Glazing", mem("spec1", 0, kf=9, a=(60, 90, 66, 82, 66, 74, 66, 66, 64), level=58), pul(1, pw=0, cut=40, res=14, a=pad(66, 64), flfo=4, fldep=30, level=76), cho=("c2", 60), l3=("tri", 46, 0, 0)),
    rev=("hall3", 48), bal=54)

sound("Yellow Cloud Ahs", "Icons", "three notes and the clouds part",
    tone("Ahs", mem("aah", 0, f=-4, a=(34, 100, 50, 94, 56, 90, 60, 88, 48), level=92, v=8), mem("aah", 0, f=6, a=(38, 100, 50, 94, 56, 90, 60, 88, 48), level=88, v=8), cho=("c1", 48), vib=(9, 40, 0), l1=("tri", 77, 38, 0), low=(8, 2)),
    tone("Cloud", mem("male1", 0, f=3, a=pad(42, 50, 88), level=86), pul(0, pw=18, cut=46, res=8, a=pad(44, 50), level=78), cho=("c2", 48), vib=(9, 40, 0), l1=("tri", 74, 40, 0)),
    rev=("hall1", 34))

sound("Coco Calliope", "Icons", "a steam organ on a beach holiday",
    tone("Whistles", mem("bamboo", 0, a=hold(24), level=88, v=10), pul(0, f=-3, pw=8, cut=43, res=4, a=dip(44, 90, 28, 14), level=94), cho=("c1", 36), vib=(7, 40, 0), l1=("tri", 79, 34, 0)),
    tone("Steam", mem("spec3", -1, a=dip(50, 70, 30, 10), level=54), mem("breath", 1, a=hold(24), level=58), cho=("c2", 50), vib=(7, 40, 0), l1=("tri", 79, 34, 0)),
    rev=("room3", 28), bal=58)

sound("China Tines", "Icons", "little hammers on something expensive",
    tone("Tines", mem("ep2", 0, a=piano(70, 46), level=94, v=18), mem("triangle", 0, a=perc(48, 44), level=46, v=26), cho=("c1", 46)),
    tone("Porcelain", mem("kalimba", 1, a=perc(56, 48), level=70, v=20), pul(1, pw=0, cut=42, a=perc(66, 50), e=(60, 0, 100, 48, 40, 50, 10, 52, 0, 40), fvel=40, level=82, v=14), cho=("c2", 46), high=(17, 1, 3)),
    rev=("hall1", 32), bal=54)

sound("Nylon Evening", "Icons", "a guitar on the balcony, strings behind the shutters",
    tone("Balcony", mem("nylon", 0, a=hold(40), level=100, v=18), pul(0, pw=30, cut=43, a=perc(62, 46), e=(50, 0, 100, 48, 44, 52, 14, 54, 0, 44), fvel=30, level=88, v=14), cho=("c1", 34), bal=46),
    tone("Shutters", saw(0, f=-5, cut=43, a=swell(66, 62), level=84), mem("ooh", 1, f=4, a=swell(68, 62), level=74), cho=("c2", 54), vib=(6, 30, 0), l1=("tri", 73, 50, 0)),
    rev=("hall2", 38), bal=58)

sound("Mirador Bamboo", "Icons", "breath first, note second, silence third",
    tone("Bamboo", mem("bamboo", 0, a=hold(30), level=92, v=16), mem("breath", 1, a=dip(52, 40, 30, 12), level=62, v=10), vib=(11, 45, 30), l1=("tri", 76, 52, 1), cho=("dim", 26)),
    tone("Throat", pul(0, pw=4, cut=42, res=2, penv=1, a=(44, 100, 50, 92, 54, 88, 56, 86, 44), level=94, v=10), mem("noise", 0, coarse=52, kf=8, a=(22, 72, 48, 42, 54, 30, 58, 26, 38), level=44), vib=(11, 45, 30), l1=("tri", 76, 52, 1), cho=("dim", 26), pe=(-20, 24, 0, 0, 0, 0, 0, 20, -14)),
    rev=("hall3", 44))

# ================================================================================================ keys

sound("Breakaway Pipes", "Keys", "drawbars, a click and a cabinet with loose screws",
    tone("Drawbars", mem("drawbars", 0, a=hold(18), level=94), mem("orgclick", 0, a=perc(40, 24), level=66, v=20), cho=("ctrem", 56, 72, 50), low=(8, 2)),
    tone("Grit", mem("loorgan", 0, a=hold(18), level=80), saw(0, cut=50, res=12, a=hold(18), level=70), cho=("c2", 56, 66, 58), high=(12, 1, 3)),
    rev=("room1", 18))

sound("Fine Line Rotor", "Keys", "an organ walking slowly round its own speaker",
    tone("Slow Wheel", mem("loorgan", 0, a=hold(24), level=94, alfo=2, aldep=24), mem("hiorgan", 0, a=hold(24), level=74, alfo=3, aldep=24), cho=("ctrem", 60, 32, 46), l2=("tri", 47, 0, 0)),
    tone("Cabinet", mem("drawbars", 0, f=3, a=hold(24), level=78), pul(1, pw=0, cut=40, a=hold(24), level=66), cho=("c1", 66), low=(9, 2)),
    rev=("room4", 26))

sound("Caped Marimba", "Keys", "wood by night, with a purple lining",
    tone("Wood", mem("marimba", 0, a=hold(40), level=100, v=20), mem("logbass", 1, a=perc(46, 36), level=66, v=12), cho=("c1", 24)),
    tone("Lining", pul(0, pw=0, cut=41, res=14, a=perc(48, 42), e=(76, 0, 100, 36, 40, 40, 0, 42, 0, 36), fvel=50, level=90, v=16), pul(0, 12, f=6, pw=44, cut=40, res=10, a=perc(42, 40), e=(70, 0, 100, 34, 36, 38, 0, 40, 0, 36), level=74, v=16), cho=("c2", 48)),
    rev=("room4", 30))

sound("Father Piano", "Keys", "half of it is a piano, and nobody asks about the other half",
    tone("Hammers", mem("midpiano", 0, a=piano(66, 38), level=96, v=20), pul(0, pw=20, cut=44, a=piano(72, 38), e=(56, 0, 100, 58, 52, 64, 24, 66, 10, 44), fvel=44, level=88, v=14), low=(8, 2), cho=("dim", 34)),
    tone("Wire", mem("ep1", 0, f=4, a=piano(72, 38), level=84, v=16), saw(0, f=-4, cut=44, a=piano(70, 38), e=(50, 0, 100, 56, 40, 60, 16, 62, 0, 44), fvel=40, level=80, v=16), cho=("c1", 44)),
    rev=("hall1", 28))

sound("Remember Flutes", "Keys", "part flute, part brass, all shoulder pads",
    tone("Flutes", mem("flutelo", 0, a=hold(26), level=86, v=12), pul(0, pw=6, cut=45, res=3, a=dip(46, 86, 32, 10), e=(24, 0, 100, 48, 50, 52, 40, 54, 36, 36), level=94, v=10), cho=("dim", 34), vib=(6, 40, 0), l1=("tri", 78, 44, 0)),
    tone("Brass", saw(0, f=4, cut=46, res=4, penv=1, a=dip(48, 78, 34, 12), e=(52, 24, 100, 48, 60, 54, 46, 56, 42, 36), fvel=40, level=88, v=14), saw(1, f=-4, cut=43, a=dip(48, 70, 34, 14), level=70), cho=("dim", 34), pe=(-10, 12, 0, 0, 0, 0, 0, 0, 0)),
    rev=("room3", 26))

sound("Pacific Warm", "Keys", "a state of strings, sixth floor, windows open",
    tone("Warmth", saw(0, f=-7, cut=46, res=2, a=pad(50, 60), e=(22, 54, 100, 60, 70, 62, 60, 64, 56, 58), level=96), saw(0, f=7, cut=46, res=2, a=pad(52, 60), e=(22, 56, 100, 60, 70, 62, 60, 64, 56, 58), level=96), cho=("c1", 58), low=(7, 4), vib=(5, 30, 0), l1=("tri", 72, 50, 0)),
    tone("Tide", mem("violinloop", 0, f=3, a=pad(54, 60), level=64), saw(-1, f=0, cut=42, a=pad(54, 60), level=82), cho=("c2", 58)),
    rev=("hall2", 34), bal=56)

sound("Faith in Pipes", "Keys", "one long chord before the guitar comes in",
    tone("Great", mem("hiorgan", 0, a=(18, 100, 40, 98, 50, 98, 50, 96, 40), level=92), mem("reed", 0, a=(20, 100, 40, 98, 50, 98, 50, 94, 40), level=62), low=(9, 2)),
    tone("Pedal", mem("loorgan", -1, a=(20, 100, 40, 98, 50, 98, 50, 96, 42), level=88), pul(1, pw=0, cut=39, a=(16, 100, 40, 98, 50, 98, 50, 96, 40), level=74), cho=("dim", 24)),
    rev=("chapel", 38))

sound("Cathedral Dust", "Keys", "full organ, cold stone, seven seconds of it",
    tone("Plenum", mem("drawbars", 0, a=(22, 100, 40, 98, 50, 98, 50, 96, 44), level=90), mem("hiorgan", 1, a=(20, 100, 40, 98, 50, 98, 50, 96, 44), level=80), cho=("dim", 30), high=(18, 1, 3)),
    tone("Undercroft", mem("loorgan", -1, f=3, a=(26, 100, 40, 98, 50, 98, 50, 96, 46), level=94), mem("reed", -1, f=-3, a=(24, 100, 40, 98, 50, 98, 50, 94, 46), level=70), low=(5, 3)),
    rev=("chapel", 48))

sound("Eighties E-Piano", "Keys", "the ballad button",
    tone("Tine", mem("ep2", 0, a=piano(74, 40), level=98, v=20), mem("bells", 0, a=perc(54, 40), level=42, v=30), cho=("c1", 46), high=(17, 1, 3)),
    tone("Bar", pul(0, pw=0, cut=39, a=piano(76, 40), e=(56, 0, 100, 50, 40, 60, 10, 62, 0, 44), fvel=60, level=92, v=12), mem("ep1", 0, f=5, a=piano(72, 40), level=78, v=18), cho=("c2", 44)),
    rev=("hall1", 26))

sound("Velvet Suitcase", "Keys", "two speakers taking turns",
    tone("Suitcase", mem("ep1", 0, a=piano(76, 34), level=98, v=16), mem("thump", 1, a=perc(36, 24), level=48, v=18), cho=("trem", 84, 44, 34), low=(8, 3)),
    tone("Bark", mem("ep2", 0, f=-3, a=piano(70, 34), level=74, v=30), pul(0, pw=12, cut=40, a=piano(72, 34), e=(66, 0, 100, 48, 40, 54, 10, 58, 0, 40), fvel=80, level=80, v=16), cho=("trem", 84, 44, 34)),
    rev=("room3", 20))

sound("Clavier Funk", "Keys", "left hand mutes, right hand misbehaves",
    tone("Clavier", mem("clavi", 0, a=piano(62, 16), level=96, v=20), mem("pick", 0, a=perc(38, 16), level=62, v=20), cho=("fl2", 34, 40, 44), high=(14, 2, 4)),
    tone("Damper", pul(0, pw=60, cut=52, res=8, a=piano(60, 16), e=(60, 0, 100, 46, 46, 50, 20, 52, 10, 20), fvel=50, level=80, v=20), saw(1, cut=48, res=6, a=perc(52, 16), e=(50, 0, 100, 40, 30, 44, 0, 44, 0, 20), level=62, v=20), cho=("fl2", 34, 40, 44)),
    rev=("room1", 12))

sound("Baroque Stab", "Keys", "powdered wig, power supply",
    tone("Plectra", mem("harpsi", 0, a=hold(24), level=100, v=8), mem("harpsiloop", 0, a=piano(66, 24), level=84, v=8), cho=("dim", 36)),
    tone("Wig", mem("harpsiloop", 1, f=4, a=piano(62, 24), level=72, v=8), pul(0, pw=70, cut=62, a=perc(56, 24), e=(40, 0, 100, 48, 40, 50, 0, 50, 0, 20), level=70, v=10), cho=("c1", 48)),
    rev=("room4", 28))

sound("Grand Illusion", "Keys", "nine feet of piano in six kilobytes",
    tone("Low Lid", mem("midpiano", 0, a=piano(68, 32), level=98, v=20, abias_pt=64 + 39, abias_lv=6), pul(0, pw=34, cut=45, a=piano(76, 32), e=(60, 0, 100, 60, 54, 68, 24, 70, 8, 40), fvel=60, level=92, v=14), low=(7, 2)),
    tone("High Lid", mem("highpiano", 0, a=piano(66, 32), level=90, v=22), saw(0, f=3, cut=43, a=piano(74, 32), e=(52, 0, 100, 56, 44, 64, 16, 66, 0, 40), fvel=60, level=82, v=16), cho=("dim", 30)),
    rev=("hall1", 24))

sound("Honky Saloon", "Keys", "the piano player is doing his best",
    tone("Left Leg", mem("midpiano", 0, f=-9, a=piano(66, 28), level=94, v=22), mem("ep1", 0, f=6, a=piano(66, 28), level=74, v=16), cho=("dim", 26), high=(14, 1, 3)),
    tone("Right Leg", mem("highpiano", 0, f=11, a=piano(62, 28), level=84, v=22), pul(0, f=-10, pw=56, cut=48, a=piano(66, 28), e=(56, 0, 100, 48, 46, 54, 14, 56, 0, 30), fvel=60, level=76, v=16), cho=("c1", 30)),
    rev=("room3", 20))

sound("Musette Corner", "Keys", "accordion, red wine, rain on the awning",
    tone("Bellows", mem("reed", 0, f=-8, a=(26, 100, 40, 98, 50, 98, 50, 96, 24), level=92, aat=9), mem("reed", 0, f=9, a=(28, 100, 40, 98, 50, 98, 50, 96, 24), level=92, aat=9), vib=(4, 40, 0), l1=("tri", 80, 40, 0), low=(9, 2)),
    tone("Buttons", mem("violinloop", 0, a=(26, 100, 40, 98, 50, 98, 50, 96, 24), level=60), pul(1, pw=40, cut=54, a=(26, 100, 40, 98, 50, 98, 50, 96, 24), level=62), cho=("dim", 34)),
    rev=("room2", 22), bal=56)

sound("Jazz Drawbars", "Keys", "eight-eight-eight, and a hint of percussion",
    tone("Manual", mem("loorgan", 0, a=hold(14), level=98), mem("orgclick", 1, a=perc(42, 20), level=70, v=10), cho=("c1", 44, 74, 54)),
    tone("Percussion", mem("orgclick", 0, a=perc(44, 20), level=72, v=14), pul(0, pw=0, cut=38, a=hold(14), level=84), cho=("ctrem", 44, 84, 40)),
    rev=("room3", 18))

# ================================================================================================ bells and mallets

sound("Gamelan Moon", "Bells", "tuned to an island, not to a piano",
    tone("Bronze", mem("vibes", 0, s=0, f=-14, a=perc(64, 54), level=92, v=18), mem("agogo", -1, s=0, f=18, a=perc(58, 50), level=74, v=18), cho=("c1", 40)),
    tone("Moon", pul(0, 7, f=20, pw=0, cut=38, a=perc(68, 56), level=84, v=14), pul(1, 2, f=-18, pw=0, cut=38, a=perc(60, 54), level=78, v=20), cho=("c2", 50), ring=True, bal=58),
    rev=("hall3", 42))

sound("Tubular Dusk", "Bells", "long tubes, long shadows",
    tone("Tubes", mem("bells", -1, a=perc(70, 62), level=92, v=16), pul(0, 7, f=6, pw=0, cut=38, a=perc(72, 62), level=80, v=12), cho=("dim", 34)),
    tone("Dusk", pul(1, 3, f=-10, pw=0, cut=38, a=perc(64, 60), level=80, v=18), pul(-1, f=0, pw=0, cut=38, a=perc(74, 64), level=88, v=10), cho=("c1", 44), ring=True, bal=54),
    rev=("chapel", 42))

sound("Music Box Attic", "Bells", "wind it twice and wait",
    tone("Comb", mem("kalimba", 1, a=perc(52, 46), level=92, v=12), pul(2, pw=0, cut=38, a=perc(52, 48), level=74, v=14), cho=("dim", 28)),
    tone("Pins", mem("vibes", 1, f=8, a=perc(54, 48), level=70, v=14), mem("chink", 1, a=perc(34, 30), level=36, v=14), cho=("c1", 34)),
    rev=("box", 34), bal=58)

sound("Crystal Rain", "Bells", "each drop with its own small echo",
    tone("Drops", mem("spec5", 0, a=perc(58, 54), level=74, v=22), mem("bells", 1, a=perc(56, 54), level=78, v=20), cho=("c2", 54)),
    tone("Puddles", pul(1, pw=0, cut=40, res=16, a=perc(60, 54), e=(66, 0, 100, 46, 36, 48, 0, 50, 0, 40), fvel=50, level=82, v=16), mem("harp", 0, a=perc(56, 50), level=70, v=16), cho=("c1", 48)),
    rev=("cross225", 34))

sound("Kalimba Lagoon", "Bells", "thumbs, tin and still water",
    tone("Thumbs", mem("kalimba", 0, a=hold(44), level=100, v=20), pul(0, pw=0, cut=39, a=perc(52, 44), level=90, v=12), cho=("dim", 28)),
    tone("Lagoon", mem("marimba", 0, a=hold(44), level=58, v=16), mem("spec2", -1, a=perc(50, 46), level=48, v=24), cho=("c1", 44)),
    rev=("hall1", 34), bal=60)

sound("Vibra Lounge", "Bells", "motor on, lights low",
    tone("Bars", mem("vibes", 0, a=perc(66, 44), level=96, v=18, alfo=2, aldep=0), pul(0, pw=0, cut=38, a=perc(72, 44), level=94, v=10, alfo=2, aldep=44), cho=("trem", 70, 36, 30), l2=("tri", 80, 0, 0)),
    tone("Motor", pul(2, pw=0, cut=38, a=perc(60, 44), level=62, v=22, alfo=2, aldep=44), mem("vibes", 0, f=4, a=perc(62, 44), level=60, v=18), cho=("trem", 70, 36, 30), l2=("tri", 80, 0, 0)),
    rev=("hall1", 28))

sound("Steel Drum Bay", "Bells", "tuned oil, warm sand",
    tone("Pan", pul(0, pw=0, cut=39, res=8, penv=1, a=perc(50, 40), e=(56, 0, 100, 40, 50, 46, 10, 50, 0, 40), fvel=40, level=96, v=16), pul(0, 12, f=9, pw=0, cut=40, a=perc(46, 40), level=82, v=20), pe=(5, 10, 0, 0, 0, 0, 0, 0, 0), cho=("c1", 34)),
    tone("Rim", mem("wood", 1, a=perc(36, 30), level=56, v=20), pul(1, 7, f=-6, pw=0, cut=39, a=perc(44, 38), level=66, v=22), cho=("dim", 34)),
    rev=("steelpan", 34))

sound("Temple Bowl", "Bells", "once round the rim is enough",
    tone("Rim Song", pul(0, f=-3, pw=0, cut=38, a=(56, 100, 74, 80, 78, 60, 80, 40, 74), level=92, alfo=4, aldep=18), pul(1, 6, f=5, pw=0, cut=38, a=(60, 90, 72, 60, 76, 40, 78, 20, 72), level=70), cho=("dim", 40), l3=("tri", 58, 0, 0)),
    tone("Strike", mem("bells", -2, a=perc(74, 70), level=84, v=16), mem("spec1", -2, a=perc(70, 68), level=54, v=16), cho=("c1", 46)),
    rev=("cave", 40))

sound("Ice Celesta", "Bells", "for a ballet with a refrigerator in it",
    tone("Celesta", mem("vibes", 1, a=perc(54, 44), level=84, v=16), pul(1, pw=0, cut=39, a=perc(56, 44), level=92, v=10), cho=("dim", 24)),
    tone("Ice", mem("spec3", 0, a=perc(46, 44), level=50, v=24), pul(3, pw=0, cut=38, a=perc(48, 42), level=58, v=20), cho=("c1", 40)),
    rev=("hall1", 30), bal=60)

sound("Toy Glock", "Bells", "found under the sofa, still in tune",
    tone("Plates", mem("xylo2", 1, a=perc(48, 36), level=72, v=18), pul(2, pw=0, cut=38, a=perc(54, 42), level=94, v=10)),
    tone("Paint", mem("triangle", 1, a=perc(44, 36), level=40, v=20), pul(3, 5, f=8, pw=0, cut=38, a=perc(44, 36), level=56, v=20), cho=("dim", 30)),
    rev=("room2", 22), bal=60)

sound("Metal Harp Tree", "Bells", "shake gently before the refrain",
    tone("Branches", mem("harp", 0, a=perc(58, 54), level=88, v=16), mem("spec4", -1, a=perc(56, 54), level=60, v=22), cho=("c2", 46)),
    tone("Leaves", pul(1, f=-7, pw=50, cut=50, res=18, a=perc(56, 54), e=(60, 0, 100, 50, 40, 54, 10, 56, 0, 44), level=74, v=14), pul(2, f=8, pw=0, cut=44, a=perc(50, 52), level=66, v=18), cho=("c1", 54), ring=True),
    rev=("hall3", 40))

sound("Paper Lantern", "Bells", "a bell with a silk thread through it",
    tone("Lantern", mem("chink", 0, a=perc(46, 46), level=62, v=18), pul(0, 12, f=4, pw=0, cut=39, a=perc(64, 54), e=(50, 0, 100, 50, 30, 52, 0, 54, 0, 40), level=92, v=12), cho=("c1", 40)),
    tone("Thread", pul(0, 19, f=-5, pw=0, cut=38, a=perc(58, 52), level=74, v=16), pul(1, 4, pw=0, cut=38, a=perc(54, 52), level=64, v=18), cho=("dim", 40), ring=True, bal=46),
    rev=("hall2", 40))

sound("Mallet Forest", "Bells", "rosewood, fog and a patient echo",
    tone("Rosewood", mem("marimba", 0, a=hold(44), level=100, v=22), pul(0, pw=0, cut=38, a=perc(50, 44), level=82, v=8)),
    tone("Canopy", mem("xylo1", 1, a=perc(44, 40), level=44, v=20), mem("aah", 0, a=(50, 70, 58, 46, 62, 28, 64, 0, 56), level=62), cho=("c1", 54)),
    rev=("cross180", 34), bal=60)

sound("Wine Glass Pad", "Bells", "wet finger, thin rim, no cheese",
    tone("Rims", pul(0, f=-4, pw=0, cut=38, a=pad(60, 60), level=92, alfo=4, aldep=14), pul(1, f=5, pw=0, cut=38, a=pad(64, 60), level=74, alfo=5, aldep=14), cho=("dim", 44), vib=(5, 30, 0), l1=("tri", 74, 40, 0), l3=("tri", 70, 0, 0)),
    tone("Glass", mem("spec6", -1, a=(58, 80, 66, 72, 66, 64, 66, 58, 60), level=40), mem("bells", 0, a=perc(54, 50), level=42, v=16), cho=("c2", 50)),
    rev=("hall3", 44), bal=60)

sound("Digital Chime", "Bells", "good morning in four partials",
    tone("Chime", pul(1, f=-3, pw=0, cut=42, a=perc(62, 50), e=(70, 0, 100, 46, 40, 52, 0, 54, 0, 40), fvel=60, level=92, v=14), pul(1, 16, f=9, pw=0, cut=38, a=perc(54, 48), level=80, v=22), cho=("c1", 44), ring=True, bal=56),
    tone("Carrier", mem("bells", 0, a=perc(60, 50), level=80, v=18), pul(0, pw=0, cut=39, a=perc(66, 52), level=82, v=8), cho=("dim", 30)),
    rev=("hall1", 32))

sound("Bell Tower Fog", "Bells", "one o'clock, or perhaps thirteen",
    tone("Tower", mem("bells", -2, a=perc(74, 68), level=96, v=14), pul(-1, 15, f=12, pw=0, cut=38, a=perc(70, 66), level=78, v=14), cho=("c1", 34)),
    tone("Fog", mem("noise", 0, coarse=20, kf=3, a=(70, 60, 66, 50, 66, 46, 66, 40, 70), level=34), mem("ooh", 0, a=(72, 78, 70, 70, 70, 60, 70, 46, 70), level=66), cho=("c2", 60)),
    rev=("chapel", 48), bal=60)

# ================================================================================================ strings

sound("Arco Ensemble", "Strings", "forty bows and one breath",
    tone("Bows", saw(0, f=-5, cut=52, a=pad(44, 50), e=(20, 40, 100, 56, 76, 60, 66, 60, 62, 50), level=96, v=8), saw(0, f=5, cut=52, a=pad(46, 50), e=(20, 42, 100, 56, 76, 60, 66, 60, 62, 50), level=96, v=8), cho=("c1", 52), vib=(6, 35, 10), l1=("tri", 76, 44, 0), high=(16, 1, 2)),
    tone("Rosin", mem("violins", 0, a=hold(40), level=66, v=14), mem("violinloop", 0, f=3, a=pad(42, 50), level=64), cho=("c2", 50), vib=(6, 35, 10), l1=("tri", 74, 40, 0)),
    rev=("hall1", 34))

sound("Silk Strings", "Strings", "soft enough to fold",
    tone("Silk", saw(0, f=-6, cut=48, a=pad(52, 56), level=96, v=6), saw(0, f=6, cut=48, a=pad(54, 56), level=96, v=6), cho=("c1", 58), low=(7, 2), vib=(5, 30, 10), l1=("tri", 74, 50, 0)),
    tone("Lining", saw(1, f=-3, cut=44, a=pad(54, 56), level=74, v=6), mem("ooh", 1, f=4, a=pad(56, 56), level=62), cho=("c2", 58)),
    rev=("hall2", 36), bal=56)

sound("Fast Bows", "Strings", "sixteenths welcome",
    tone("Spiccato", mem("violins", 0, a=hold(26), level=86, v=18), saw(0, f=-4, cut=54, a=dip(50, 84, 34, 8), e=(24, 0, 100, 46, 70, 50, 56, 52, 50, 34), level=94, v=14), cho=("dim", 40), high=(16, 1, 2)),
    tone("2nd Desk", mem("bow", 0, a=hold(26), level=70, v=16), saw(0, f=6, cut=52, a=dip(50, 82, 34, 10), level=88, v=12), cho=("c1", 48), vib=(5, 35, 10), l1=("tri", 77, 44, 0)),
    rev=("room4", 28))

sound("Planet Strings", "Strings", "eight voices, one very large sky",
    tone("Orbit", saw(0, f=-9, cut=54, res=3, a=pad(50, 58), e=(24, 60, 100, 64, 66, 64, 50, 64, 46, 58), level=96), pul(0, f=8, pw=44, pw_lfo=2, pw_depth=34, cut=54, a=pad(50, 58), level=90), cho=("c2", 60), l2=("tri", 52, 0, 0)),
    tone("Ring", saw(1, f=4, cut=50, a=pad(54, 58), level=78), saw(-1, f=-4, cut=46, a=pad(52, 58), level=82), cho=("c1", 60), low=(6, 3)),
    rev=("hall2", 34))

sound("Legato Velvet", "Strings", "a line for the left hand of the conductor",
    tone("Line", saw(0, f=-4, cut=47, a=(40, 100, 50, 94, 56, 92, 60, 90, 50), level=96, v=8), saw(0, f=4, cut=48, a=(42, 100, 50, 94, 56, 92, 60, 90, 50), level=94, v=8), cho=("c1", 46), vib=(8, 40, 14), l1=("tri", 77, 48, 1), low=(8, 2)),
    tone("Velvet", mem("celloloop", 0, a=(38, 100, 50, 94, 56, 90, 60, 88, 50), level=72), mem("cello", 0, a=hold(40), level=62, v=12), cho=("dim", 40), vib=(8, 40, 14), l1=("tri", 76, 48, 1)),
    rev=("hall1", 32), mode=5, porta=24)

sound("Chamber Four", "Strings", "two violins, a viola, a cello, no conductor",
    tone("Violins", mem("bow", 0, a=hold(30), level=84, v=14), mem("violinloop", 0, f=-3, a=(34, 100, 50, 92, 56, 88, 60, 86, 40), level=84, v=8), vib=(9, 40, 14), l1=("tri", 78, 46, 1), cho=("dim", 26), low=(8, 2)),
    tone("Cello", mem("cello", 0, a=hold(30), level=78, v=14), mem("celloloop", 0, f=4, a=(36, 100, 50, 92, 56, 88, 60, 86, 40), level=82, v=8), vib=(9, 40, 14), l1=("tri", 75, 50, 1), cho=("dim", 26)),
    rev=("room4", 30))

sound("Octave Strings", "Strings", "disco, but the good year",
    tone("Low Desk", saw(0, f=-6, cut=54, a=pad(38, 46), e=(26, 20, 100, 52, 66, 56, 56, 58, 50, 44), level=94, v=8), saw(0, f=6, cut=54, a=pad(40, 46), level=92, v=8), cho=("c1", 54)),
    tone("High Desk", saw(1, f=-5, cut=52, a=pad(40, 46), level=90, v=8), saw(1, f=7, cut=52, a=pad(42, 46), level=88, v=8), cho=("c2", 56), high=(17, 1, 2), vib=(6, 35, 0), l1=("tri", 77, 40, 0)),
    rev=("hall1", 32))

sound("Solo Cello", "Strings", "one chair, one light",
    tone("Cello", mem("cello", 0, a=hold(26), level=86, v=16), mem("celloloop", 0, a=(30, 100, 48, 92, 56, 88, 60, 88, 36), level=96, v=10, aat=9), vib=(11, 45, 20), l1=("tri", 76, 54, 1), low=(9, 2)),
    tone("Body", saw(0, cut=46, res=6, a=(34, 100, 48, 90, 56, 86, 60, 86, 36), level=72, v=8), mem("contra", 1, a=hold(26), level=48, v=16), vib=(11, 45, 20), l1=("tri", 76, 54, 1), high=(10, 3, 3)),
    rev=("hall1", 30), mode=5, porta=20)

sound("Tremolo Bows", "Strings", "something is behind the door",
    tone("Shiver", saw(0, f=-6, cut=52, a=pad(40, 46), alfo=4, aldep=64, level=96, v=8), saw(0, f=6, cut=52, a=pad(42, 46), alfo=5, aldep=64, level=96, v=8), cho=("c1", 48), l3=("tri", 88, 0, 0)),
    tone("Door", mem("violinloop", 0, a=pad(40, 46), level=70, alfo=4, aldep=0), saw(1, f=3, cut=48, a=pad(46, 46), alfo=4, aldep=70, level=74), cho=("c2", 50), l3=("tri", 90, 0, 0)),
    rev=("hall2", 34))

sound("Pizz Quartet", "Strings", "tiptoe",
    tone("Fingers", mem("pizz", 0, a=hold(26), level=100, v=22), pul(0, pw=16, cut=44, a=perc(44, 34), e=(46, 0, 100, 36, 36, 40, 0, 42, 0, 34), fvel=40, level=74, v=14), cho=("dim", 26)),
    tone("Tiptoe", mem("upright", 0, a=hold(26), level=66, v=20), mem("nylon", 0, a=perc(44, 30), level=54, v=20), cho=("dim", 26)),
    rev=("room4", 30), bal=58)

sound("Horns n Strings", "Strings", "the last reel",
    tone("Horns", mem("bones", 0, a=hold(36), level=62, v=14), saw(0, f=-3, cut=45, res=2, a=(42, 100, 54, 90, 58, 86, 60, 84, 48), e=(38, 46, 100, 56, 70, 60, 56, 62, 50, 48), fvel=50, level=96, v=12), cho=("dim", 40), low=(8, 3)),
    tone("Strings", saw(0, f=5, cut=52, a=pad(50, 54), level=90, v=6), saw(1, f=-4, cut=50, a=pad(52, 54), level=82, v=6), cho=("c1", 56), vib=(6, 35, 0), l1=("tri", 75, 48, 0)),
    rev=("hall2", 34))

sound("Low Strings", "Strings", "the floor of the orchestra",
    tone("Basses", saw(-1, f=-4, cut=48, a=pad(46, 50), level=98, v=8), saw(0, f=4, cut=48, a=pad(48, 50), level=88, v=8), cho=("c1", 44), low=(5, 4)),
    tone("Rosin", mem("contra", 0, a=hold(36), level=80, v=18), mem("celloloop", -1, a=pad(42, 50), level=74), cho=("dim", 36)),
    rev=("hall1", 32))

sound("Phased Violins", "Strings", "Paris, a loft, four slow phasers",
    tone("Loft", saw(0, f=-7, cut=58, a=pad(48, 54), level=94), saw(0, f=7, cut=58, a=pad(50, 54), level=94), cho=("fl1", 58, 30, 60)),
    tone("Paris", saw(1, f=0, cut=54, a=pad(52, 54), level=80), pul(0, pw=60, cut=50, a=pad(48, 54), level=74), cho=("fb", 60, 26, 56), high=(17, 1, 2)),
    rev=("hall2", 32))

sound("String Machine", "Strings", "a rainbow in a wooden box",
    tone("Rainbow", saw(0, f=0, cut=60, a=pad(40, 52), level=92), saw(1, f=0, cut=58, a=pad(40, 52), level=88), cho=("c2", 70), high=(18, 1, 3)),
    tone("Box", saw(0, f=3, cut=56, a=pad(42, 52), level=84), saw(1, f=-3, cut=56, a=pad(42, 52), level=78), cho=("c2", 74, 56, 60)),
    rev=("hall1", 28))

sound("Epic Swell", "Strings", "keep holding, it is still coming",
    tone("Coming", saw(0, f=-6, cut=43, res=3, a=(82, 100, 66, 98, 66, 96, 66, 96, 66), e=(60, 88, 100, 74, 80, 70, 70, 70, 66, 64), level=98), saw(0, f=6, cut=43, res=3, a=(83, 100, 66, 98, 66, 96, 66, 96, 66), e=(60, 90, 100, 74, 80, 70, 70, 70, 66, 64), level=98), cho=("c1", 56), low=(6, 4)),
    tone("Still", saw(1, f=4, cut=42, a=(86, 100, 66, 98, 66, 96, 66, 96, 66), e=(50, 90, 100, 74, 80, 70, 70, 70, 66, 64), level=84), mem("bones", 0, a=swell(74, 66), level=40), cho=("c2", 56)),
    rev=("hall3", 42))

sound("Harp n Strings", "Strings", "a door made of notes",
    tone("Harp", mem("harp", 0, a=perc(62, 54), level=94, v=18), pul(0, pw=14, cut=42, a=perc(60, 52), e=(46, 0, 100, 46, 40, 50, 0, 52, 0, 40), fvel=40, level=92, v=14), cho=("dim", 30)),
    tone("Strings", saw(0, f=-5, cut=46, a=swell(66, 60), level=84), saw(0, f=6, cut=46, a=swell(68, 60), level=84), cho=("c1", 58), vib=(5, 30, 0), l1=("tri", 74, 50, 0)),
    rev=("hall2", 38), bal=57)
