# Changelog

## 0.2.1 (2026-11-30)

- The grid now makes the start of each bar the strongest line, then the
  beats, then the lines in between. REAPER's keys are col_gridlines2 for
  the measure, col_gridlines3 for the beat and col_gridlines for in
  between; the theme had them the other way round, so the off-beat lines
  stood out more than the bar lines. The MIDI editor grid is fixed the same
  way. A test keeps the order.

## 0.2.0 (2026-11-29)

- Two versions of the theme, both built by `install` and by the NIRUX
  theme hook: NIRUX (as before) and NIRUX Vintage, the same theme with the
  track and mixer meters as backlit VU faces (cream and amber, ink for the
  level, a red band over 0 dB). `--variant standard|vintage|all` for
  `build`, `install` and `apply`; `status` shows the variant of each theme.
- NIRUVU, a needle VU meter (JSFX) in the NIRUX VU style: true VU
  ballistics (300 ms), 0 VU reference (-18 dBFS by default), stereo or one
  needle, a peak lamp, and an embedded UI for the mixer strip and the track
  panel. Installed into `Effects/NIRUX`, with the scripts "NIRUX - Toggle
  NIRUVU on selected tracks", "NIRUX - Add NIRUVU to all tracks" and
  "NIRUX - Remove NIRUVU from all tracks", which also show it in the mixer.
- Menus, the menu bar, dialogs, lists, edit fields and buttons in NIRUX
  colours on Linux (`libSwell-user.colortheme`); a file of your own is
  backed up once and put back by `uninstall.sh`.
- Scrollbars drawn like the plugins' sliders: a dark inset track and a
  raised thumb with a grip notch that lights in the accent while it is
  dragged, in both layouts. The NIRUX layout now has its own scrollbar.
- Items stand clearly off the empty lanes in every theme: raised item
  bodies and bright (or, in light themes, dark) peaks and MIDI notes.
- Empty send slots in the mixer no longer show a small knob each.
- NIRUX layout: the mixer shows the FX inserts (with embedded FX such as
  NIRUVU) and the sends above the strip when it is taller than the strip;
  the track panel has a place for embedded FX; the mixer shows the record
  mode as IN with a small arrow instead of a cut input name ("In..1").
- Reapertips layout: the volume and pan values of a selected track are
  bright and readable in dark themes, and text over light track colours is
  lightened instead of darkened.
- A second loader script, "NIRUX - Load NIRUX Vintage theme".

## 0.1.0 (2026-11-29)

- First release: `nirux-reapertheme` draws a NIRUX theme for REAPER in the
  style of the NIRUX AUDIO plugins with the kit's canvas, palette, fonts and
  8x8 retro font: plugin knobs as knob strips, lamp buttons, fader caps,
  amber meters, LCD transport, retro pixel toolbar icons, and every REAPER 7
  colour from the NIRUX palette.
- Themes: the current NIRUX theme (with appearance.toml overrides, like the
  plugins), Niru Noir, Nord, Satie, Carl Larsson and the other NIRUX themes.
- Layouts: built on your computer from an installed Reapertips theme (same
  placement, every picture redrawn, for personal use), or the NIRUX layout
  written for this project. 100, 150 and 200 %.
- `install`, `build`, `apply` (only while REAPER is closed, with a backup of
  reaper.ini), `status` and `status --json`; a ReaScript that loads the
  theme without a restart; install.sh and uninstall.sh.
