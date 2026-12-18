# NIRUX REAPER THEME

A NIRUX theme for REAPER, drawn in the style of the NIRUX AUDIO plugins:
dark brushed panels, thin lines, the theme's accent on knobs and lamps,
retro pixel letters and icons, and an LCD for the time display. It follows
your NIRUX theme (Niru Noir, Nord, Satie, Carl Larsson and the rest, with
your appearance.toml overrides), so REAPER, the desktop and the plugins
look like one family.

**Status: 0.5.0** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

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

Four versions, all installed:

- **NIRUX**: the track and mixer meters are the plugins' amber LED meters.
- **NIRUX Vintage**: the same theme with the track and mixer meters as
  backlit VU faces, cream and amber like the VU of NIRUVERB, ink for the
  level and a red band over 0 dB.
- **NIRUX Studio**: the modern one. Flat and calm, in the same NIRUX
  colours (see [NIRUX Studio](#nirux-studio) below).
- **NIRUX Studio Wood**: NIRUX Studio with a little wood, like the wooden
  cheeks of the NIRUX AUDIO plugins (see
  [NIRUX Studio Wood](#nirux-studio-wood) below).

With them comes **NIRUVU**, a needle VU meter as a JSFX effect that you
can show in any mixer strip or track panel (see below), and the colours
of REAPER's menus, menu bar and dialogs on Linux.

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

![NIRUX Vintage, Niru Noir: VU meters in the mixer and the track panel, NIRUVU in the mixer strips](docs/screenshots/noir-vintage.png)

| NIRUVU | Menus, Niru Noir |
| --- | --- |
| ![NIRUVU](docs/screenshots/niruvu.png) | ![Menu](docs/screenshots/noir-menu.png) |

![NIRUSTRIP over the NIRUX theme, Niru Noir](docs/screenshots/noir-nirustrip.png)

![Niru Satie](docs/screenshots/satie-arrange.png)

## NIRUX Studio

NIRUX Studio is the same NIRUX theme without the retro hardware: no
brushed metal, screws, bevels or VU glass. It is built from a few matte
tonal layers of your NIRUX theme (the window, the track and mixer panels
one step up, the arrange view a calm field between them), with small
rounded corners, one pixel separators and generous space.

![NIRUX Studio in Niru Noir](docs/screenshots/studio-noir-arrange.png)

- **Your theme's colours.** Every surface, the text and the accent come
  from the NIRUX theme, like in the other versions, and the theme follows
  NIRUX when you change it. Light themes get light panels and dark ones
  dark panels.
- **Tracks and mixer.** Slim, opaque channel strips. The track colour is a
  slim stripe: at the left of a track, on top of a mixer strip. A selected
  track gets a wider stripe, a fine accent line and a soft tint of the
  accent instead of a heavy background. Mute, solo and the other buttons
  are flat; when one is on it is filled: the accent for FX, phase, monitor
  and the other switches, yellow for solo, orange for mute, red for record.
  The record arm is a ring that becomes a solid red disc.
- **Meters.** Thin meters with a smooth green, yellow and red gradient and
  a fine one pixel peak line, drawn by REAPER itself (solid, not striped).
- **Faders and knobs.** Flat fader caps with an accent line on a thin
  track; small round pan and width knobs with the value as an accent arc.
- **Everything else.** Transport, toolbar and item icons are smooth line
  icons; labels are Noto Sans instead of the retro pixel font; the time
  display, ruler, envelope lanes, MIDI editor (ivory and graphite keys,
  notes in shades of the accent by velocity) and scrollbars are flat in
  the same way. The grid keeps its order: the bar line is the strongest,
  then the beat, then the lines in between.

| NIRUX Studio, Niru Carl Larsson | MIDI editor, Niru Noir |
| --- | --- |
| ![Carl Larsson](docs/screenshots/studio-carl-larsson-mixer.png) | ![MIDI editor](docs/screenshots/studio-noir-midi.png) |

![NIRUX Studio in Niru Nord, NIRUVU in two mixer strips](docs/screenshots/studio-nord-mixer.png)

## NIRUX Studio Wood

NIRUX Studio Wood is NIRUX Studio with a little wood, the way studio
hardware sits between wooden end cheeks. Everything else is NIRUX Studio
as it is.

![NIRUX Studio Wood in walnut, Niru Noir](docs/screenshots/studio-wood-walnut-noir-arrange.png)

- **Where the wood is.** Narrow cheeks at both ends of the transport,
  cheeks on both sides of the master strip in the mixer (the end of a
  console) and a thin rail under the name of each mixer strip. Buttons,
  knobs, meters, the toolbar, the MIDI editor and the arrange view have no
  wood, and neither have the track panels: their left edge is the track
  colour.
- **The plugins' wood.** The wood is drawn by the NIRUX AUDIO kit, the same
  engine that draws the plugins' cheeks, and it is walnut or ebony as the
  plugins' setting says: `cheeks = "walnut"`, `"ebony"` or `"off"` in
  `~/.config/nirux-audio/config.toml`, or in NIRUSETTINGS (Studio, NIRUX
  AUDIO plugins). When you change it in NIRUSETTINGS, the installed NIRUX
  Studio Wood themes are built again in the new wood at once
  (`nirux-reapertheme sync-wood`, see below); after editing the file by
  hand, run `nirux-reapertheme sync-wood` yourself. NIRUX also builds the
  themes again on a theme change and on updates. With `"off"` NIRUX Studio
  Wood looks exactly like NIRUX Studio. `--wood walnut|ebony|off` chooses
  for one build.
- **When the wood changes.** `nirux-reapertheme sync-wood` builds every
  installed NIRUX Studio Wood theme again whose wood is not the setting,
  with the NIRUX theme and layout it was built with. It writes only those
  theme files: no other theme, script, effect, `reaper.ini` or menu colour
  file, and it never starts, stops or signals REAPER. A running REAPER
  keeps the theme it has loaded, so you get a notification: REAPER shows
  the new wood the next time the theme is loaded (Options > Themes, or the
  action *NIRUX - Load NIRUX Studio Wood theme*) or after a restart.
- **Made for stretching.** REAPER stretches its pictures to fit, so the
  wood is straight grain that runs the way a part is stretched, without
  knots or screws: the cheeks run down, the rail runs along. In the NIRUX
  layout the transport keeps a cheek's width free at each end and the
  master strip is two cheeks wider, at 100, 150 and 200 %.
- **In your Reapertips layout.** Every element stays where it is and the
  wood never covers one. The layout puts the master meter, the volume
  value and the menu button right at the left edge of the master strip,
  so the master strip has one narrow cheek, on its right side only, in
  the margin the layout leaves free there. The layout shows no name field
  in the mixer, so the rail runs at the top of the track number field,
  right under the name. The transport cheeks are the same as in the NIRUX
  layout. (The screenshots here show the NIRUX layout; a theme built from
  Reapertips stays on your computer.)

| Mixer, walnut, Niru Noir | Mixer, ebony, Niru Noir |
| --- | --- |
| ![Walnut](docs/screenshots/studio-wood-walnut-noir-mixer.png) | ![Ebony](docs/screenshots/studio-wood-ebony-noir-mixer.png) |

| Ebony, Niru Noir | Walnut, Niru Carl Larsson |
| --- | --- |
| ![Ebony](docs/screenshots/studio-wood-ebony-noir-arrange.png) | ![Carl Larsson](docs/screenshots/studio-wood-walnut-carl-larsson-mixer.png) |

## Install

NIRUX installs the prebuilt bundle from the GitHub release
(`nirux-reapertheme-VERSION-x86_64-linux.tar.gz`, checked against the SHA-256 that
NIRUX pins): no cargo and no build, a few seconds. To install a
downloaded bundle yourself, unpack it and run
`./install.sh --prebuilt .` in its folder. The steps below build from
source.

Every release also publishes the program as a separate
assets, a `nirux-app` file that tells NIRUX what each one is, and
`SHA256SUMS` over all assets. Newer NIRUX versions install these into a
program generation and update them with small deltas; the bundle stays for
older ones.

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

It installs `nirux-reapertheme` in `~/.local/bin` and puts these into
every REAPER it finds (`~/.config/REAPER` and the portable
`~/.local/opt/reaper`, each that has a `reaper.ini`):

- `ColorThemes/NIRUX.ReaperThemeZip`, `ColorThemes/NIRUX
  Vintage.ReaperThemeZip`, `ColorThemes/NIRUX Studio.ReaperThemeZip` and
  `ColorThemes/NIRUX Studio Wood.ReaperThemeZip` (your current NIRUX
  theme);
- `Effects/NIRUX/niruvu.jsfx`, the NIRUVU meter;
- `Scripts/NIRUX/`: `NIRUX - Load NIRUX theme.lua`, `NIRUX - Load NIRUX
  Vintage theme.lua`, `NIRUX - Load NIRUX Studio theme.lua`, `NIRUX - Load
  NIRUX Studio Wood theme.lua` and the three NIRUVU scripts;
- `libSwell-user.colortheme`, the colours of menus and dialogs (see below).

Then choose a theme in REAPER with **Options > Themes > NIRUX** (or NIRUX
Vintage, NIRUX Studio or NIRUX Studio Wood), run a loader script from the
action list, or close REAPER and run `nirux-reapertheme apply`
(`--variant vintage`, `--variant studio` or `--variant studio-wood` for the
other three).
`./install.sh --apply` does that last step for you. `./uninstall.sh`
removes all of it again; other themes are never touched.

## Use

```
nirux-reapertheme install [--theme T] [--variant V] [--wood W] [--layout L] [--apply]
nirux-reapertheme build   [--theme T] [--variant V] [--wood W] [--layout L] [--out DIR] [--from PATH]
nirux-reapertheme apply   [--theme T] [--variant V]
nirux-reapertheme sync-wood [--wood W]
nirux-reapertheme status  [--json]
```

- `--theme`: `current` (the default: your NIRUX theme, resolved like the
  plugins do), `noir`, `nord`, `satie`, `carl-larsson`, or another NIRUX
  theme. `build --theme all` builds the four.
- `--variant`: `standard`, `vintage`, `studio`, `studio-wood` or `all`.
  `build` and `install` make all four by default; `apply` takes `standard`
  unless you say `vintage`, `studio` or `studio-wood`.
- `--wood`: the wood of NIRUX Studio Wood: `setting` (the default: the
  NIRUX AUDIO plugins' `cheeks` setting), `walnut`, `ebony` or `off`.
- `--layout`: `auto` (the default: Reapertips when it is installed, else
  NIRUX), `reapertips` or `nirux`.
- `install` writes `NIRUX.ReaperThemeZip`, `NIRUX Vintage.ReaperThemeZip`,
  `NIRUX Studio.ReaperThemeZip` and `NIRUX Studio Wood.ReaperThemeZip` for
  `--theme current` and `NIRUX (Noir).ReaperThemeZip`, `NIRUX Studio
  (Noir).ReaperThemeZip` and so on for a named theme, plus NIRUVU, the scripts and the menu colours. Other
  themes are never written.
- `apply` makes the theme REAPER's theme at the next start (`lastthemefn5`
  in `reaper.ini`). It refuses while REAPER runs, because REAPER writes the
  file when it quits; the old file is kept as
  `reaper.ini.nirux-reapertheme.bak`. While REAPER runs, load the theme with
  Options > Themes or the NIRUX script.
- `sync-wood` builds the installed NIRUX Studio Wood themes again in the
  wood of the `cheeks` setting (or `--wood`), each with its own theme and
  layout, and writes nothing else (see
  [NIRUX Studio Wood](#nirux-studio-wood)). NIRUSETTINGS runs it when the
  setting changes.
- `status` shows the NIRUX theme in use, the REAPER folders, whether
  Reapertips is there, the NIRUX themes installed (with their variant), the
  one REAPER uses, NIRUVU and the state of the menu colours.

The theme follows the NIRUX theme when `nirux-reapertheme install` runs
again; NIRUX runs it on a theme change and when it updates its extras.
Load the new theme in REAPER with the NIRUX script (a keyboard shortcut on
it makes that one key press).

## NIRUVU, the needle VU meter

NIRUVU is a JSFX effect: a VU meter with a needle, drawn like the VU of the
NIRUX AUDIO plugins (a cream face lit from behind, a black needle, a red
band from 0 VU, the plugins' retro letters). It has true VU ballistics (the
needle reaches 99 % of a step in 300 ms, with about 1.5 % overshoot), a
reference level for 0 VU (-18 dBFS by default: a sine whose peak is at
-18 dBFS reads 0 VU), stereo needles (two faces when there is room, else
one face with a black L and a red R needle) or one needle for L+R, and a
peak lamp. Audio passes through unchanged.

Put it on a track like any effect (FX browser: **JS: NIRUVU vintage
needle VU (NIRUX)**), or use the scripts in the action list:

- **NIRUX - Toggle NIRUVU on selected tracks** puts it last in the FX
  chain of each selected track and shows it in the mixer strip, or removes
  it from a track that has it;
- **NIRUX - Add NIRUVU to all tracks** and **NIRUX - Remove NIRUVU from
  all tracks**.

The scripts turn on REAPER's embedded UI in the mixer for the meter. To
show it in the track panel too (or to hide it), right-click NIRUVU in the
FX list: **Show embedded UI in TCP** or **in MCP**. Both theme layouts make
room for it: in the mixer, a mixer taller than the strip shows the FX
inserts and the sends above the strip, and the meter sits in the FX list;
in the track panel it sits at the right of a track that is tall enough.

## Menus and dialogs

On Linux, REAPER's menus, menu bar, dialogs, lists, edit fields and buttons
are drawn by SWELL, which takes its colours from `libSwell.colortheme` next
to REAPER and then from `libSwell-user.colortheme` in REAPER's resource
folder. `install` writes that second file in the NIRUX colours (one file
for all four versions of the theme, since REAPER reads it only at start
and not per theme; tooltips are the plugins' LCD), and NIRUX rewrites it on
a theme change. REAPER reads it when it starts.

If you already have a `libSwell-user.colortheme` of your own, it is kept as
`libSwell-user.colortheme.nirux-reapertheme.bak` the first time, and
`uninstall.sh` puts it back. The NIRUX file starts with the line
`; made by nirux-reapertheme`: delete that line and the file is yours,
`install` leaves it alone.

## How it is made

- `src/palette.rs` takes the colours from the kit (`niruaudio::gui::theme`:
  the NIRUX theme, appearance.toml, Omarchy outside NIRUX, Niru Noir as the
  fallback) and adds what REAPER needs: lanes, grid, items, peaks, record
  red, solo amber.
- `src/draw` draws a picture by what its name says it is, at the size and
  with the pink and yellow stretch markers of the picture it replaces.
  `src/draw/studio.rs` is NIRUX Studio's drawing and `src/draw/vicons.rs`
  its line icons; `src/draw/wood.rs` is the wood of NIRUX Studio Wood,
  drawn with the kit's cheeks (`niruaudio::gui::cheeks`).
  Pictures it has no drawing for (the long tail of toolbar icons in a local
  layout) are repainted pixel by pixel into NIRUX colours on a coarse pixel
  grid.
- `src/colors.rs` and `src/fonts.rs` write the `.ReaperTheme`: all REAPER 7
  colour keys and the fonts (Noto Sans and JetBrains Mono, which every NIRUX
  computer has).
- `assets/rtconfig.txt` is the NIRUX layout (WALTER), `assets/images.txt`
  the size and markers of each of its pictures.
- `src/local.rs` reads an installed Reapertips theme for the local layout.
- `assets/niruvu.jsfx` and `src/niruvu.rs` are NIRUVU (the retro letters
  come from the kit); `assets/niruvu_*.lua` its scripts.
- `src/swell.rs` writes the menu and dialog colours.

## Licence

MIT. The pictures are drawn with the fonts and the retro font of the NIRUX
AUDIO kit. REAPER is
a trademark of Cockos Incorporated; this project is not affiliated with
Cockos or with Reapertips.
