# Roadmap

What exists, how sure we are of it, and what is missing. The evidence is in [docs/CIRCUIT.md](docs/CIRCUIT.md).

## How exact is it?

| Part | Against what | How close |
|---|---|---|
| A drawn partial, alone | the original's own program, in an emulator checked against a real unit | 0.1 to 0.3 dB in every band; a steady saw cancels to −48 dB |
| Envelopes, LFOs, key follow, tuning | the same | the same tables, to a rounding error; four small exceptions, listed |
| Equalizer, chorus | the same | cancel to −24 to −53 dB |
| Reverbs 1 to 16 | the same | decay within a few per cent, levels within 0.6 dB above 300 Hz |
| Reverbs 17 to 32 | nothing | the kind is right, the rest is ours |
| All 128 sounds, everything on | the same | 1.1 dB in the median; the original differs from itself by 0.8 |
| The wave memory | public recordings, by loudness, balance and decay | related, not the same: ours are other instruments |
| Any of this | the instrument itself | not known |
| Any of this | an ear | not known |

## Next

- Listen, with players and with a real unit.
- The host's own preset menu. For now the sounds live in the panel and answer to program changes.
- Dropping a `.syx` on the window. For now the folder is the door.
- A standalone application, then Mac and iPad (AUv3).
