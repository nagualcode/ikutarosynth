"""Small corrections, found by measuring: the first drafts of the sounds were played beside records of their kind, and what
separated the two (brightness, the weight of each partial, the width of the chorus) was brought together, within limits.

Name: cutoff of the drawn partials; levels of the four partials; high and low equalizer; chorus balance of the two tones.
"""

VOICING = {
    "Glass Kingdom": (3, -1, -2, -2, -2, -1, 2, 13, -2),
    "Machine Rain Dance": (3, 2, -4, 2, -2, 3, -1, 14, -9),
    "Sail Away Pizz": (11, -1, 3, 0, 0, 1, -1, -13, 0),
    "Say So Stabs": (14, 1, 2, -2, 4, -1, 0, 18, 5),
    "Opening Credits": (5, -2, -2, 6, -3, 1, 0, 14, 25),
    "Mirror Glance": (-2, -1, 1, 0, 0, 2, -4, -6, -5),
    "Two Hearts Pad": (7, -1, 0, 0, -1, -3, -2, 18, 6),
    "All Right Choir": (-3, -2, 0, 1, 2, -2, 1, 10, -14),
    "Heart Horns 87": (12, 1, 1, -1, 0, 5, -3, -19, -18),
    "Final Glass": (-3, -1, -1, -3, -1, -3, 5, 7, -2),
    "Yellow Cloud Ahs": (2, -3, -1, -14, 6, -3, 6, -11, -24),
    "Coco Calliope": (8, -7, -10, 6, 1, 8, -4, 3, -20),
    "China Tines": (9, -2, 0, 1, 2, 7, -3, -1, -5),
    "Nylon Evening": (-2, 1, -3, 0, -3, -2, 0, 16, -1),
    "Mirador Bamboo": (14, -3, 3, 5, -13, 8, -4, 0, 1),
    "Breakaway Pipes": (1, -2, 2, 0, -1, 3, -1, 16, 11),
    "Fine Line Rotor": (4, 3, 1, -4, 1, -2, 3, -9, 0),
    "Caped Marimba": (6, -1, 0, -1, 2, 0, 1, 1, -9),
    "Father Piano": (4, 0, 3, 2, -2, 1, -1, -22, -7),
    "Remember Flutes": (14, 0, -3, 1, 0, 4, -1, -24, -24),
    "Eighties E-Piano": (0, 0, 0, 0, 0, -3, 2, 17, 10),
    "Arco Ensemble": (9, 0, 0, -1, -1, 2, -1, 0, -2),
    "Golden Brass": (14, 1, 1, 0, 1, 5, -2, 7, 3),
    "Sweep City": (8, 0, 0, 0, 0, 3, -1, 24, 10),
    "Village Session": (3, 1, 0, 0, 3, -3, 4, 25, 19),
    "Nightmare Door": (14, -9, 3, 4, 6, 8, -4, 15, 14),
    "Intruder": (-4, 2, 1, 6, -9, 8, -4, 1, -2),
    "Detective Groove": (14, 6, -3, -5, 6, 4, -4, -24, -24),
    "Horns n Strings": (11, 0, 1, 0, 0, 2, -2, 12, 8),
    "Vibra Lounge": (0, 4, -5, -1, -1, 2, -1, -18, -2),
    "Gamelan Moon": (-3, 6, -7, -14, -5, 8, -4, -24, -20),
    "Metal Harp Tree": (-4, -4, -3, 6, 1, -1, -4, -9, 7),
}

# What the same comparison says about whole families, for the sounds that have no record to stand beside.
FAMILY = {"Strings": 7, "Winds & Leads": 7, "Pads": 4, "Keys": 3, "Bells": 1, "Plucks": 3, "Motion": 2, "Icons": 4}
