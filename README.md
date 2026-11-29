# NIRUX REAPER THEME

A NIRUX theme for REAPER, drawn in the style of the NIRUX AUDIO plugins:
dark brushed panels, thin lines, the theme's accent on knobs and lamps,
retro pixel letters and icons, and an LCD for the time display. It follows
your NIRUX theme (Niru Noir, Nord, Satie, Carl Larsson and the rest, with
your appearance.toml overrides), so REAPER, the desktop and the plugins
look like one family.

**Status: 0.1.0** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

![NIRUX theme in Niru Noir](docs/screenshots/noir-arrange.png)

## What it is

`nirux-reapertheme` is a small program that draws the theme on your
computer. Every picture of the theme (buttons, knob strips, faders, meters,
track and mixer panels, transport, toolbar icons, the MIDI editor's piano
and note colours) is drawn with the NIRUX AUDIO kit's own canvas, palette,
fonts and 8x8 retro font, so the knobs are the plugins' knobs and the lamps
are the plugins' lamps. It also writes every colour REAPER 7 has (arrange
view, grid, items and waveforms, MIDI editor, envelopes, markers and
regions, selection, cursors, meters, routing) and the fonts, and packs it
all as a `.ReaperThemeZip`.

Two layouts:

- **Your Reapertips layout.** If the Reapertips theme is in REAPER's
  ColorThemes, the NIRUX theme is built on your computer from that theme's
  own layout: every element stays exactly where it is, every picture the
  layout uses is drawn again in the NIRUX style at the same size (also the
  150 % and 200 % pictures), the layout's text colours follow the NIRUX
  theme, and its theme adjuster settings keep working. Nothing of
  Reapertips is part of this program or this repository, and the result
  stays on your computer: it is for your own use.
- **The NIRUX layout.** Without Reapertips (or with `--layout nirux`) the
  theme brings its own layout, written for this project: record arm, name,
  volume knob, FX and envelopes on the first row of a track, pan and routing
  below, the meter and the mute, solo and phase column at the right; in the
  mixer the FX button and pan knob on top, then input and arm, meter, fader
  and buttons, the name and number at the bottom. It works in REAPER 7 (and
  6) at 100, 150 and 200 %.

The screenshots here show the NIRUX layout.

| Niru Carl Larsson | MIDI editor, Niru Noir |
| --- | --- |
| ![Carl Larsson](docs/screenshots/carl-larsson-arrange.png) | ![MIDI editor](docs/screenshots/noir-midi.png) |

![NIRUSTRIP over the NIRUX theme, Niru Noir](docs/screenshots/noir-nirustrip.png)

![Niru Satie](docs/screenshots/satie-arrange.png)

## Install

With NIRUX:

```
nirux extras install nirux-reapertheme
```

From source (Rust 1.85 or newer; the installer offers to install cargo):

```
git clone https://github.com/nirucon/nirux-reapertheme
cd nirux-reapertheme
./install.sh
```

It installs `nirux-reapertheme` in `~/.local/bin` and puts
`NIRUX.ReaperThemeZip` (your current NIRUX theme) into every REAPER it finds
(`~/.config/REAPER` and the portable `~/.local/opt/reaper`, each that has a
`reaper.ini`), together with the script `Scripts/NIRUX/NIRUX - Load NIRUX
theme.lua`. Then choose it in REAPER with **Options > Themes > NIRUX**, run
the script from the action list, or close REAPER and run
`nirux-reapertheme apply`. `./install.sh --apply` does that last step for
you. `./uninstall.sh` removes the program, the NIRUX themes and the script;
other themes are never touched.

## Use

```
nirux-reapertheme install [--theme T] [--layout L] [--apply]
nirux-reapertheme build   [--theme T] [--layout L] [--out DIR] [--from PATH]
nirux-reapertheme apply   [--theme T]
nirux-reapertheme status  [--json]
```

- `--theme`: `current` (the default: your NIRUX theme, resolved like the
  plugins do), `noir`, `nord`, `satie`, `carl-larsson`, or another NIRUX
  theme. `build --theme all` builds the four.
- `--layout`: `auto` (the default: Reapertips when it is installed, else
  NIRUX), `reapertips` or `nirux`.
- `install` writes `NIRUX.ReaperThemeZip` for `--theme current` and
  `NIRUX (Noir).ReaperThemeZip` and so on for a named theme. Only that file
  is written.
- `apply` makes the theme REAPER's theme at the next start (`lastthemefn5`
  in `reaper.ini`). It refuses while REAPER runs, because REAPER writes the
  file when it quits; the old file is kept as
  `reaper.ini.nirux-reapertheme.bak`. While REAPER runs, load the theme with
  Options > Themes or the NIRUX script.
- `status` shows the NIRUX theme in use, the REAPER folders, whether
  Reapertips is there, the NIRUX themes installed and the one REAPER uses.

The theme follows the NIRUX theme when `nirux-reapertheme install` runs
again; NIRUX runs it on a theme change and when it updates its extras.
Load the new theme in REAPER with the NIRUX script (a keyboard shortcut on
it makes that one key press).

## How it is made

- `src/palette.rs` takes the colours from the kit (`niruaudio::gui::theme`:
  the NIRUX theme, appearance.toml, Omarchy outside NIRUX, Niru Noir as the
  fallback) and adds what REAPER needs: lanes, grid, items, peaks, record
  red, solo amber.
- `src/draw` draws a picture by what its name says it is, at the size and
  with the pink and yellow stretch markers of the picture it replaces.
  Pictures it has no drawing for (the long tail of toolbar icons in a local
  layout) are repainted pixel by pixel into NIRUX colours on a coarse pixel
  grid.
- `src/colors.rs` and `src/fonts.rs` write the `.ReaperTheme`: all REAPER 7
  colour keys and the fonts (Noto Sans and JetBrains Mono, which every NIRUX
  computer has).
- `assets/rtconfig.txt` is the NIRUX layout (WALTER), `assets/images.txt`
  the size and markers of each of its pictures.
- `src/local.rs` reads an installed Reapertips theme for the local layout.

## Licence

MIT. The pictures are drawn with the fonts and the retro font of the NIRUX
AUDIO kit. REAPER is
a trademark of Cockos Incorporated; this project is not affiliated with
Cockos or with Reapertips.
