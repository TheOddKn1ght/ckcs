# Recorded keyboard sounds

These keyboard recordings are by Thomas Lai (`tplai`), from
https://github.com/tplai/kbsim at commit
`ba103f3b0afa9dab80447aa2e7e2ed80b6bd80e4`.

- Clicky: Kailh Box Navy (`boxnavy`)
- Tactile: Drop Holy Panda (`holypanda`)
- Deep: Gateron Ink Black (`blackink`)
- Cream: NovelKeys Cream (`cream`)
- Topre: Topre (`topre`)
- Buckling: Buckling Spring (`buckling`)
- Alpaca: Alpacas (`alpaca`)
- Blue Alps: SKCM Blue Alps (`bluealps`)
- Red Ink: Gateron Red Ink (`redink`)
- MX Black: Cherry MX Black (`mxblack`)
- MX Blue: Cherry MX Blue (`mxblue`)
- MX Brown: Cherry MX Brown (`mxbrown`)
- Tealios: Turquoise Tealios (`turquoise`)

The original repository distributes these assets under the MIT license:
https://github.com/tplai/kbsim/blob/ba103f3b0afa9dab80447aa2e7e2ed80b6bd80e4/LICENSE.md
The complete notice is included in `KBSIM-LICENSE.txt`.

## Additional recordings

These come from other open-source keyboard apps, pinned by commit. Each app sliced
its source recordings into single keystrokes; CKCS converts those slices as above.

- Linear Red, Clicky Blue: Keyboard Sound Dataset, red and blue switches,
  © 2020 Sony Corporation, MIT (https://zenodo.org/records/16564409), via
  https://github.com/gabrimatic/switchtone. Notice in `SONY-KEYBOARD-DATASET-LICENSE.txt`.
- Condenser: "typing.wav" by Dustin_Davis, CC0 (https://freesound.org/s/399603/), via switchtone.
- MX Clear: humi74, CC0 (https://freesound.org/s/412926/), via
  https://github.com/abraraltaf92/mechanify.
- MX Red: handygaber, CC0 (https://freesound.org/s/499773/), via mechanify.
- Gateron Black: el_boss, CC0 (https://freesound.org/s/643559/), via mechanify.
  Releases and two presses are mechanify's pitch-shifted or derived copies of real presses.
- Office: Keyboard Soundpack #1 by unicaegames, Cherry KC 1000, CC0
  (https://opengameart.org/node/122745), via mechanify. Releases are derived from presses.
- Desk: StavSounds, Foxfire-, alpinemesh, yottasounds, CC0
  (https://freesound.org/people/StavSounds/packs/42151/), via
  https://github.com/zordhalo/clatterbox.

Mechanify and clatterbox sources have no Space recordings, so Space (and, for
mechanify, Enter and Backspace) uses further generic presses. The conversion
script is `scripts/import-extra-recordings.py`.

## Conversion

CKCS converts the original MP3 recordings to mono 48 kHz PCM WAV and trims
leading silence. Release samples are played at 55% of press gain. No synthetic
keyboard sounds are used. `provenance.json` records every upstream path and
source/output SHA-256. The conversion script is `scripts/import-recordings.py`.

Variations are derived at startup from the recordings above by resampling
(pitch), one-pole filtering, and peak-matched gain. No extra audio files ship:

- Thock: Gateron Ink Black, lower and softened
- Dampened: Drop Holy Panda, muted
- Crisp: Cherry MX Blue, higher and brighter
- Marble: NovelKeys Cream, higher and brighter
- Vintage: Buckling Spring, lower and warmer
- Lubed: Gateron Red Ink, lower and smoother
- Pebble: Kailh Box Navy, higher and brighter
- Typewriter: Kailh Box Navy, lower, softened and brighter
- Pop: Drop Holy Panda, higher and brighter
- Boom: Gateron Ink Black, lower and softened
- Chalk: NovelKeys Cream, lower, softened and brighter
- Bubble: Topre, higher and brighter
- Cushion: Topre, lower and softened
- Terminal: Buckling Spring, higher and brighter
- Butter: Alpacas, lower and softened
- Tile: Alpacas, higher and brighter
- Retro: SKCM Blue Alps, lower, softened and brighter
- Chirp: SKCM Blue Alps, higher and brighter
- Spark: Gateron Red Ink, higher and brighter
- Stomp: Cherry MX Black, lower and softened
- Clack: Cherry MX Black, higher and brighter
- Silent: Cherry MX Brown, lower and muted
- Velvet: Turquoise Tealios, lower and softened
- Aqua: Turquoise Tealios, higher and brighter
- Chunky: Cherry MX Blue, lower and softened

MX Blue provides five generic press recordings and one generic release recording.
Space, Enter, and Backspace reuse its generic press/release recordings; these
fallbacks retain the actual upstream paths and hashes in `provenance.json`.
