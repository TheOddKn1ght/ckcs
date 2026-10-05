# Recorded keyboard sounds

All bundled keyboard recordings are by Thomas Lai (`tplai`), from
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

CKCS converts the original MP3 recordings to mono 48 kHz PCM WAV and trims
leading silence. Release samples are played at 55% of press gain. No synthetic
keyboard sounds are used. `provenance.json` records every upstream path and
source/output SHA-256. The conversion script is `scripts/import-recordings.py`.

MX Blue provides five generic press recordings and one generic release recording.
Space, Enter, and Backspace reuse its generic press/release recordings; these
fallbacks retain the actual upstream paths and hashes in `provenance.json`.
