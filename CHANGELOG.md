# Changelog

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
