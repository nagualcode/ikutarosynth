# Ikutaro Synth

*A short true attack, a long imagined tail. Everything in between is left to the listener, who has never complained.*

<a class="bmc" href="https://buymeacoffee.com/jardimsonoro" rel="noopener">
    <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" width="217" height="60" loading="lazy">
</a>

AU · VST3 · CLAP. macOS, Windows and Linux.

![The first page](docs/screenshot.png)

## What is it, exactly?

In the spring of a certain year somebody noticed that the ear makes up its mind in the first tenth of a second. Give it the real beginning of a sound, a hammer, a breath, a fingernail, and it will believe anything you say afterwards. Memory was expensive that year. The ear was free.

So the beginnings were recorded, very short, and the rest was drawn: a pulse or a saw, already filtered, worked out one number at a time by something that could add very quickly and preferred not to multiply. The two were laid side by side, a little chorus was poured over them, then a hall. For about four years nobody could switch on a radio without hearing the result.

Ikutaro Synth is that idea, written again from the beginning. Two tones. Two partials in each. A hundred small memories, all of them our own. Eight choruses, thirty-two spaces, three slow oscillators a tone, and a hundred and twenty-eight sounds that you will swear you have heard somewhere.

It does not emulate a machine. It does the same sums. How we know that they are the same, how closely, and where they are not, is written down in [docs/CIRCUIT.md](docs/CIRCUIT.md), which is long and has very few jokes in it.

## Installing

| System | What to do |
|---|---|
| macOS | Unzip, run `./install.sh` (or copy `Ikutaro Synth.component` / `.vst3` / `.clap` into `~/Library/Audio/Plug-Ins/…`). If macOS objects to an unsigned stranger: `xattr -cr ~/Library/Audio/Plug-Ins/Components/"Ikutaro Synth.component"` |
| Windows | Copy `Ikutaro Synth.vst3` to `C:\Program Files\Common Files\VST3` and/or `Ikutaro Synth.clap` to `C:\Program Files\Common Files\CLAP` |
| Linux | Copy `Ikutaro Synth.vst3` to `~/.vst3` and/or `Ikutaro Synth.clap` to `~/.clap` |

It is an instrument: put it on a MIDI track. In Ableton Live it appears under Plug-ins → Jardim Sonoro → Ikutaro Synth. Nothing phones home. In the period concerned it would have had to use a modem.

## First contact (in five minutes)

1. Load it. You get **Glass Kingdom**. Play a wide chord with an added ninth and hold it. You may now say "oh".
2. Look at the four shapes. The circle is a memory: that is the glass. The triangles are saws: that is the bed under it. Drag the white dot on the left edge up and down, and you will hear them apart.
3. Click the name at the top. Choose **Sail Away Pizz** and play four notes a bar. Resist singing.
4. Choose **Machine Rain Dance** and hold the lowest C you have. Go and make tea. It will manage.
5. Drag the planet in *Filter* upwards for a sunrise, sideways for a whistle.
6. Click any of the four shapes. This is the other page, where everything is. Take a corner of an envelope and pull.
7. Press the arrow that goes into a tray, give your sound a name, press Enter. It is now on your own shelf, in a small file that will outlive all of us.

## The first page

| Plate | What it is |
|---|---|
| **Composition** | The four partials. A **circle** is remembered, a **square** is a pulse, a **triangle** is a saw; what is drawn on each is its own wave. Louder is larger. A ring around one means that it is multiplied by its neighbour. The left and right edges balance the two shapes of each tone, the bottom edge the two tones. Click a shape to open it. |
| **Filter** | Up and down for the cutoff, sideways for the resonance. Memories have no filter and do not mind. |
| **Attack · Release** | The two white dots. Left half and right half of the plate. |
| **Vibrato · Speed** | Up for more of it, right for faster. The speed belongs to all three slow oscillators. |
| **Chorus**, **Reverb** | How much. Which one is written in the corner and belongs to the sound; you change it on the other page. |
| **Output** | The large pill is the volume. **Porta** slides from note to note. **Chase** makes the other tone repeat what you play, a little later and a little softer. **Grain** is the word length of the time: a faint breath around quiet notes, on by default, because it was. **16 · 32 · 64** voices (the original company had sixteen). The last pill is the tuning. |

All of these are offsets on top of the sound in force: in the middle, you hear it as it was made. Another sound puts them back there.

Everywhere: up or right is more, Shift is slower, a double click is where it was, the wheel works. No virtual keyboard. You have one.

The square in the corner is **silence, now**. It has no other function and does it very well.

## The other page

![The other page](docs/screenshot-edit.png)

Six places along the top, two partials and a tone twice over, and one for the whole patch. The small lamp on a partial says whether it is heard.

| Place | What is there |
|---|---|
| A drawn partial | Wave, pitch, pulse width and what moves it; the filter with its five-stage envelope, key follow and bias; the amplifier with its own |
| A remembered partial | Which of the hundred memories, its pitch, the amplifier |
| A tone | The **structure** (which partials are drawn, which remembered, and whether they are added or multiplied), chorus, a two-band equalizer, three LFOs, vibrato, the pitch envelope |
| The patch | Whole, dual, split, separate or solo; transpositions, the space, what the bender and the pressure do, portamento, chase |

The pictures under the numbers are the truth, not illustrations: the wave is computed by the same code that you hear.

A value you have changed wears a blue dot. A double click takes it back to what the sound came with.

## The hundred memories

Forty-seven beginnings that end by themselves (marimba, hammer, nail file, steam, lips), twenty-nine loops that do not (organs, voices, seven spectra of broken glass), and twenty-four **runs**: windows laid over several memories at once, so that they are read one after another without a pause for thought. Runs are where machines come from. *Revolution Works* is almost nothing else.

All of them are ours. The beginnings were cut from public-domain recordings of real instruments or worked out from recipes; the loops are recipes. `tools/grow_bank.py` grows the whole garden from seed, half a megabyte of it.

## The sounds

A hundred and twenty-eight, on eight shelves.

![The shelves](docs/screenshot-sounds.png)

| Shelf | What to expect |
|---|---|
| Icons | Sixteen that need no introduction and are not going to get one. |
| Keys | Pianos that are half something else, organs, a clav, a suitcase, seven seconds of cathedral. |
| Bells | Tubes, bowls, glasses, an attic. |
| Strings | From forty bows to one chair. |
| Pads | Things that arrive slowly and stay. |
| Winds & Leads | Brass with shoulder pads, breath, taxis at night. |
| Plucks | Basses, guitars, koto, harp. |
| Motion | Hold one key. Step back. |

They carry small hints, at the bottom of the shelf. The hints are as far as we go.

**Your own.** Sounds you keep are written as ordinary system-exclusive banks (`.syx`) in

| System | Folder |
|---|---|
| macOS | `~/Library/Audio/Presets/Jardim Sonoro/Ikutaro Synth` |
| Windows | `%APPDATA%\Jardim Sonoro\Ikutaro Synth` |
| Linux | `~/.local/share/Jardim Sonoro/Ikutaro Synth` |

Any bank of sixty-four that speaks the same dialect can be put in that folder and will appear under *Yours*. If you kept one on a floppy disk since the period, congratulations on the floppy disk.

## Recipes

- **The ballad.** *Glass Kingdom*, both hands, one chord every two bars, always with a second too many in it. Do not hurry. Somebody is about to walk through rain.
- **The ballad, at the point where the drums come in.** *Two Hearts Pad* on the left, *Eighties E-Piano* on the right, reverb a little up.
- **A crime series.** *Detective Groove*, one low key, held. Speak softly over it about the case.
- **Seaside.** *Sail Away Pizz*, sixteenths, everything on the beat. If it sounds cheap you are playing too few notes.
- **Church.** *Cathedral Dust*. Play, take your hands away, and listen to seven seconds of architecture.
- **An entire documentary about the sea.** *Ocean Sigh* and *Slow Tide*, one finger each.
- **Something that was not on the radio.** Any sound; other page; tone; turn the structure to one with a ring in it; move the coarse pitch of the second partial until the cat leaves; come back one step.

## At the wheel

| Controller | What it does |
|---|---|
| Bender | As far as the patch says, 0 to 12 semitones |
| CC 1 | Vibrato, as deep as the sound says |
| Pressure | Vibrato, bend, brightness, level: every sound has its own opinion |
| CC 7, CC 11 | Volume, expression. A pedal that has only ever said zero is taken for one that is not there |
| CC 64, CC 65 | Hold, portamento |
| CC 120, CC 123 | Silence at once; all keys up |
| Program change | The 128 sounds, in the order of the shelves |

## Questions occasionally asked

**Is it a sample library?** Half a megabyte is not a library. It is a leaflet.

**Is there AI in the sound?** No. There is addition.

**Does it need a big computer?** Sixteen voices use about half a per cent of one core of a recent Mac, and all sixty-four a little over one. When nobody plays, it sleeps, and an instrument that is asleep costs nothing.

**Why do two low notes together sound slightly different every time?** Because the slow oscillators do not wait for you. They did not then, either.

**There is a faint noise around very quiet notes.** Yes. That is *Grain*. Press it, and it is 2026 again.

**Is it affiliated with anybody?** No. It is not made, sponsored or approved by any manufacturer of musical instruments. There is no recording, no memory chip and no factory sound of theirs in it. All names are used up by their owners.

**Who is Ikutaro?** Somebody without whom a good part of the music you like would have been made with something else.

**Which records is it on?** Play the sixteen Icons in order, at a party. Count the hands that go up.

## Building from source

```
cargo test --release --lib --no-default-features --features rt-paranoid
cargo truce install --au2 --user     # or --vst3 / --clap
```

Rust, [truce](https://crates.io/crates/truce) and egui. Some of the furniture:

```
src/dsp/            the sound, one file per stage
src/ui/             the panel
assets/waves.bin    the hundred memories
assets/font/        lettering (an open typeface) and its licence
factory/            the sounds, as two system-exclusive banks
tools/              how the memories were grown and the sounds written
docs/CIRCUIT.md     the engineering record
```

`cargo run --release --no-default-features --bin ikutaro-render -- play out.wav "Glass Kingdom" ballad` plays a phrase without a host.

Found something that sounds wrong? Open an issue with the sound, the key and how hard you played. Pull requests are welcome; so are recordings of anything the original company left lying around.

## Licence

MIT, Jardim Sonoro. The lettering is Outfit, under the [SIL Open Font License](assets/font/Outfit-OFL.txt). The recordings behind some of the memories are in the public domain (CC0), by [Versilian Studios](https://versilian-studios.com); thank you.

All product names, trademarks and registered trademarks belong to their owners. Any resemblance to a particular year is intentional.
