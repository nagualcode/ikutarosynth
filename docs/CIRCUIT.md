# Ikutaro Synth: the engineering record

What is in here, where every number comes from, how close it is, and what is missing. The guide book is the [README](../README.md).

Evidence tags:

| Tag | Meaning |
|---|---|
| [FIRMWARE] | what the original's own program does, run and watched on our bench |
| [UNIT] | measured on real units by others, who published it (§11) |
| [MEASURED] | read off sound by us |
| [MAN] | owner's manuals, service notes, MIDI implementation |
| [PATENT] | a patent |
| [PRESS] | magazines of the time, collectors' pages |
| [INFER] | deduced, not observed |
| [DESIGN] | a decision of ours |

Nobody has listened to this document. Where it says *checked*, a program compared numbers.

## 1. What was taken apart, and what was not

The subject is Roland's *linear arithmetic* synthesis as it was in the D-50 and its rack version D-550 (1987): short recorded attacks beside waves that are computed already filtered, two partials to a tone, two tones to a patch, digital chorus and reverb after them [MAN].

On the bench there were:

- program ROM images of the instrument (versions 2.10 and 2.22 and the processor's internal ROM), supplied by the owner of this project;
- the manuals, the MIDI implementation and the service notes with their schematics [MAN];
- [vhla-synth](https://github.com/sittner/vhla-synth), a gateware reconstruction with an emulator, whose author checked the chips word by word against a real D-550 [UNIT]. It runs the original program. It is what we compared with;
- [munt](https://github.com/munt/munt), Nuked-MT32, [dsynkant](https://github.com/ngeiswei/dsynkant), PicoFaceD5 and fm1-d50, read for what they know about the same family;
- 82 public recordings of a D-50, among them its factory sounds, two runs of the wave memory and a single partial or two [MEASURED].

There was **no instrument**, and there were **no images of the wave memory**.

How these were used matters:

- The emulator and the other projects are under the GPL or LGPL, Ikutaro Synth is under MIT. They stayed in folders of their own, notes in and samples out. **No code of theirs is in this repository.** The engine was written from laws and formulas, and several of its solutions are not the machine's: it has closed formulas in floating point where the machine has logarithm tables and shift registers.
- **No byte of any ROM is in here**, neither program nor waves nor sounds. The waves are ours (§4), the 128 sounds are ours (§9).
- The original program was made to play *our* sounds with *our* waves, and the two outputs were subtracted from each other. That is what §8 reports.

## 2. The machine in one drawing

```
 keys ─► processor (µPD78312, 10.24 ms clock) ─► ramps ─┐
                                                        ▼
        LA32, 32 slots ×  { drawn wave | wave memory } × level ─► ring ─┐   32 kHz
                                                                        ▼
        two tones ─► equalizer ─► chorus (MB87137) ─► reverb (MB87126) ─► 16 bits ─► filter
```

Everything runs at 32 kHz [MAN, UNIT]. So does Ikutaro, whatever the rate of the host, because the edges of the drawn waves, the noise of the loops read four octaves down and the reverb's colour all depend on it. The way to the host's rate is part of the sound too (§7).

## 3. A drawn partial

One period of the phase θ has two stretches, [0, d) up and [d, 1) down. With the cutoff *x* in octaves above the partial's own pitch and the pulse width *w* in octaves:

```
 k = 4 · 2^x                 quarter sines that would fit into the period
 d = ½ · 2^(−min(w, x))      the first stretch, never shorter than its two quarters
 u = (θ − a) · k             quarters since the edge at a = 0 or d
 v = min(1, (b − θ) · k)     quarters to the next edge at b = d or 1
 edge = sin(π/2 · min(u, v))
 ring = g · sin(π/2 · min(x, 1)) · r(u) · sin²(π/2 · v) · 2^(−λ u / 64)
 y = ± (edge + ring) · [cos 2πθ, for a saw] · 2^(level/16 − 16)
```

r(u) is a sine of the edge's own frequency, squared in its first quarter so that it starts without a corner. For a resonance R of 0 to 30, with n = R + 1: g = 2 · 2^(n/4 − 8), and λ is one of 127, 64, 48, 32, 20, 12, 8, 4, chosen by n / 4 (one more on the second stretch) [UNIT, checked].

What follows from it, and was heard before it was understood:

- With the cutoff at the pitch nothing but the quarters is left: a sine. Below the pitch the sine gets quieter, 12 dB per octave.
- A saw is the pulse times the cosine of its own phase, so **at the same coarse pitch it sounds an octave above the pulse** [FIRMWARE].
- Sixteen steps of level or cutoff are an octave: 0.376 dB a step.
- The step of the phase is a whole number, found with twelve bits of a logarithm. Two partials a cent apart beat at the rate this rounding leaves them; ours are rounded the same way (`laws::phase_step`). Without that the two outputs did not cancel for more than a second.
- The output of each partial has 14 bits. That is the control called *Grain*.

**Multiplied.** In four of the seven structures the second partial is multiplied by the first (its last sample, one frame late). The second one's own level then stands at full scale: it knows neither tremolo nor the ten steps (3.8 dB) at which every other partial rests, and what is louder than full scale wraps around [UNIT, FIRMWARE].

**Ramps.** Envelopes are straight lines in level steps. A ramp of speed *s* moves 2^(s/8)/1.024 steps a second, and the program chooses *s* from the time on the panel and the distance to go, so the time does not depend on the distance [FIRMWARE]. The five stages, velocity, key follow and the bias points are whole-number arithmetic in ours as well, because its rounding decides how soft a soft note is. Our formulas against the program's tables: equal, except pitch envelope times (within 2.4 %), vibrato depth (2 of 127), portamento (3 of 255) and pitch envelope levels (1 of 252).

**Slow oscillators.** Three to a tone, stepped every 10.24 ms: 2^(rate/10)/4096 of a period a step, from 42 s to 25 Hz. They run freely unless the sound says otherwise. The corners are rounded with a time constant of 2 ms.

**One after another.** The lower tone begins about 3 ms after the upper one [FIRMWARE]. Two partials at the same pitch in different tones therefore add up differently from sound to sound, and in the original also from note to note.

## 4. The wave memory

A hundred entries over 262 144 words: 47 that end, 29 loops, and 24 windows that lie over several of them and run through them in a circle. The order and the lengths are those of the original's directory, because the windows only make sense that way [UNIT]. The contents are ours (`tools/grow_bank.py`):

- **Where they come from.** Cuts of the public-domain (CC0) libraries VCSL and VSCO 2 CE by Versilian Studios, or recipes of modes, strings and noise. The loops are harmonic recipes; for a few the amplitudes were read off the same free recordings.
- **What they were aimed at.** Loudness, the balance of nine octaves and the decay in eight steps: seventeen numbers an attack. For 26 of the 47 attacks those numbers were measured on the public recordings, in which the machine reads its memory from end to end [MEASURED]. For the other 21 they are what we know about the instrument in question [DESIGN]. For the first of the seven glassy spectra the frequencies of the strongest lines were measured; the other six are climbing relatives of it [DESIGN].
- **What that means.** A marimba in here is a marimba of the same weight, not the same marimba. The most famous attacks will be recognised, and they will not cancel against the original.

All pitched waves are tuned to 125 Hz times a power of two, within a few cents (one of the xylophones and the log drum are 9 to 11 cents off by our estimator).

## 5. A tone

- **Equalizer** [FIRMWARE, UNIT]. A low shelf and a peak. Two things are not on the panel: a boost of *g* dB lowers the whole tone by g/2, and the peak is about half as sharp as the number says.
- **Chorus** [FIRMWARE, UNIT]. Two delay lines, each read in two places that swing in mirror image; types differ in where the second line gets its input and in what comes back to the first. Delays, swings, rates and gains are in `dsp/chorus.rs`. Program version 2.22 brings the chorus back 1.2 dB lower than what is published for the D-550's 1.02; we follow 2.22. The result arrives one sample late, two for the upper tone, which with the direct sound beside it is a colour, and is in ours.

## 6. The space

Types 1 to 16 were measured from their impulse responses in the emulator (which are those of the program's own coefficients); types 17 to 32 are not in a machine without its battery memory. We knew only what kind of space each of them is, and **designed them** [DESIGN].

A room (`dsp/reverb.rs`) is nine early reflections, four all-passes in a row and six combs with a one-pole loss in each: the pattern of the original's program, described by eleven numbers a type instead of a list of instructions. Echoes are two lines; gates are ten reflections of a diffused sound.

Against the original, types 1 to 16: decay times in four bands within a few per cent, levels within 0.6 dB above 300 Hz, the correlation of the sides alike. Open: between 100 and 300 Hz ours reads 4 dB lower with our test click. The click has little energy there and the sounds do not show the difference; the cause has not been found.

## 7. The way out

The original's converter runs at 32 kHz and is followed by a filter that rises by 1.45 dB towards 8 kHz, is back at zero at 13 and falls into a wall at 15 [UNIT]. `dsp/output.rs` has the same curve in the 48 taps that bring the sound to the host's rate, checked to 0.35 dB at six rates. Below 20 Hz the output capacitors take over.

The original without its memory tunes to A = 442 Hz [FIRMWARE]; Ikutaro is at 440 and has a control for it.

## 8. How close it is

**Subtracted from each other**, sample by sample, with our waves and our sounds on both sides. −20 dB means that the waveforms agree to a tenth, −48 dB to a quarter of a per cent:

| What | What is left |
|---|---|
| A steady saw, dry | −48.5 dB |
| The same through *Dimension*, chorus alone | −48.3 dB |
| Chorus types 1 to 5 and 8 | −33 to −53 dB |
| Chorus types 6 and 7 | −16 dB: their tremolo runs freely, the phases do not meet |
| Equalizer, three settings | −24, −28, −39 dB |
| Tones on separate outputs | −46 dB |
| Whole notes, from the key to silence | −18 to −29 dB |

**By spectrum and loudness**, all 128 sounds, one key held 1.6 s and released, everything on. The original does not repeat itself from one key to the next, because its slow oscillators run on. So the yardstick is the original against itself, with the same key pressed at another moment:

| Median over 128 sounds (90 % are below) | Ikutaro against the original | The original against itself |
|---|---|---|
| Spectrum, 12 bands from 60 Hz to 14 kHz | 1.1 dB (2.3) | 0.8 dB (1.7) |
| Loudness | 0.4 dB (1.4) | 0.4 dB (1.1) |
| Envelope, windows of 0.1 s, down to −40 dB | 1.9 dB | 1.7 dB |

Partials alone, without effects and with their oscillators at rest, agree to 0.1 to 0.3 dB in every band. What remains above is free phases, the sixteen spaces that are ours, and in slow swells a noise 12 dB lower than the original's at −103 dB.

**Not compared:** our waves against the real wave memory, note for note; anything against a real unit; anything against an ear.

## 9. The sounds, and what they allude to

All 128 were written for this instrument, in the language of `tools/sounds.py`. No factory sound was copied, no number of theirs is in here, and none of ours carries one of their names. Thirty-two were then held beside public recordings of the sounds they are related to, and brightness, balance and width were brought together within limits (`tools/voicing.py`); that comparison was of spectra, by a program [MEASURED].

The records are those that collectors' pages and magazines name for the relatives of these sounds [PRESS]. We have not checked them against the records, and at least one is disputed.

| Sound | What it has in mind |
|---|---|
| Glass Kingdom | the glass and strings on The Bangles, *Hazy Shade of Winter*; New Order, *Vanishing Point*; Don Henley, *New York Minute* |
| Machine Rain Dance | Miles Davis, *Catémbe*; Boy Meets Girl, *Waiting for a Star to Fall*; OMD, *Dreaming*; Mylène Farmer, *Allan* |
| Sail Away Pizz | Enya, *Orinoco Flow*; Prince, *Lovesexy* |
| Say So Stabs | Foreigner, *Say You Will*; Rick Astley; Kim Wilde |
| Opening Credits | Gary Numan; Don Henley, *The End of the Innocence*; Prince |
| Violet Pulse | Seal, *Violet* |
| Mirror Glance | Michael Jackson, *Man in the Mirror* |
| Two Hearts Pad | Michael Jackson, *I Just Can't Stop Loving You* |
| All Right Choir | Eric Clapton, *Bad Love*; Erasure |
| Heart Horns 87 | Taylor Dayne, *Tell It to My Heart*; Paula Abdul, *Straight Up*; Spagna, *Call Me* |
| Final Glass | the first season of *Star Trek: The Next Generation* |
| Yellow Cloud Ahs | the voices at the beginning of *The Simpsons* |
| Coco Calliope | Mr. President, *Coco Jamboo*; Rick Wakeman |
| China Tines | Confetti's, *C in China* |
| Nylon Evening | Mike Francis |
| Mirador Bamboo | Johnny Hallyday, *Mirador* |
| Breakaway Pipes | Queen, *Breakthru* |
| Fine Line Rotor | The Cars, *Fine Line* |
| Caped Marimba | Prince, *Batman* |
| Father Piano | George Michael, *Father Figure* |
| Remember Flutes | Michael Jackson, *Remember the Time* |
| Pacific Warm | 808 State, *Pacific State* |
| Faith in Pipes | George Michael, *Faith* (disputed) |
| Revolution Works | Jean-Michel Jarre, *Révolution industrielle*; Björk |

The other shelves allude to kinds of music rather than to records.

## 10. The engine as a program

- 32 samples at a time, on a grid of its own, so that the output does not depend on the host's buffer. A key is heard one millisecond after the block it was pressed in, always the same millisecond.
- Everything the formula of §3 takes as a power of two is a straight line in the exponent, so it is worked out at the two ends of a block and multiplied in between. No branch, no table and no library call is left inside the loops, and the compiler does four samples at once. Two short loops instead of a long one, because a processor has 16 or 32 registers and not 40.
- A tone without voices, a chorus or a reverb that is turned all the way down, and a partial that the original's 14 bits would leave nothing of, are not computed. After half a second below −120 dB the engine sleeps, and gives exact zeros.
- The filter table for a rate exists once for all instances, the wave memory once for all processes.

What that did, in per cent of one core, at 48 kHz:

| | Apple M1 | Intel Mac | 2.3 GHz server |
|---|---|---|---|
| *Glass Kingdom*, 16 voices | 1.78 → 0.42 | 4.17 → 1.01 | 1.91 → 0.56 |
| *Machine Rain Dance*, 16 voices | 1.07 → 0.36 | 2.57 → 0.89 | 1.19 → 0.48 |
| *Two Hearts Pad*, 64 voices | 6.55 → 1.25 | 13.7 → 3.04 | 6.79 → 1.68 |
| Four drawn partials, 16 voices | 0.49 | 1.21 | 3.15 → 0.72 |
| Four remembered partials, 16 voices | 0.36 | 0.88 | 0.64 → 0.45 |
| Only the reverb's tail | 0.09 | 0.33 | 0.35 → 0.16 |
| Asleep | 0 | 0 | 0 |

(The two Macs are those of the test service, shared with others; each number is the best of several runs. Where there is one number, the time before was not taken on that machine.)

| | Before | After |
|---|---|---|
| Memory of an instance at 44.1 kHz | 273 kB | 188 kB, and 84 kB once for all |
| Starting the first instance at 44.1 kHz | 100 ms | 13 ms |
| Starting the next one | 100 ms, unless one was running | 0.04 ms |
| A frame of the panel, before the graphics card | 0.41 ms | 0.30 ms |

The sound before subtracted from the sound after, all 128 sounds, a chord and its release: −77 dB in the median, −65 dB at worst. The largest single difference is 0.0003 of full scale, about the grain of the original's own words.

**Checked on Macs** (Apple Silicon and Intel, macOS 15), by the workflow in `.github/`: `auval -strict` and pluginval at strictness 10 pass. The Audio Unit on an M1 and the VST3 on Linux play the same chord to −111 dB.

## 11. Sources

- Roland D-50 and D-550 owner's manuals, MIDI implementation, service notes and supplement [MAN]
- US patent 4,715,257, A. Hoshiai and H. Endo for Roland, filed 1986: reading a stored wave between its samples [PATENT]
- M. Russ, *L.A. Synthesis: What Is It?*, Sound On Sound, June 1987, with an interview of the man who thought of it [PRESS]
- P. Wiffen, *Synth School, Part 5*, Sound On Sound, December 1997 [PRESS]
- vhla-synth, `docs/`: registers of the wave chip, the chorus and reverb chips, the output stage, measured on a D-550 [UNIT]
- munt; Nuked-MT32; dsynkant; PicoVintageSynthCollection; fm1-d50 [UNIT]
- The recordings of synthmania.com, for measuring only [MEASURED]
- VCSL and VSCO 2 CE, Versilian Studios, CC0

## 12. Refuted along the way

- *The images of the internal ROM are of another version of the processor.* They carried the jumps of a display modification. With those undone the program starts.
- *The original is tuned to 440.* Without its battery memory it is at 442, and nothing cancels until one knows.
- *Both partials of a ring pair rest ten steps down, like all others.* Only the first does. The second was 3.8 dB too quiet, and too clean at the top, until sound number 121 was compared.
- *Saw and pulse at the same coarse pitch are the same note.* An octave apart.
- *A pitch can be a real number.* It can, but then slow beats run at another speed.
- *Factory sounds with the closest numbers would be the most faithful.* They would, and they are somebody's work.

## 13. What is missing

- An ear, a real unit, and players.
- The wave memory of the original, to know how far our attacks are from it. If you own the instrument, and the images of its two wave chips, they can be measured without ever being copied.
- Spaces 17 to 32 as they were.
- The cause of the 4 dB between 100 and 300 Hz in the reverb's test click.
