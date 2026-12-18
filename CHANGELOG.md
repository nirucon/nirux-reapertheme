# Changelog

## 0.5.0 (2026-12-18)

- NIRUX Studio Wood follows the cheeks setting by itself: the new command
  `nirux-reapertheme sync-wood` builds every installed NIRUX Studio Wood
  theme again whose wood is not the NIRUX AUDIO plugins' `cheeks` setting
  (or `--wood`), with the NIRUX theme and the layout (NIRUX or your
  Reapertips) it was built with. NIRUSETTINGS 0.17 runs it when you change
  the setting. It writes only those theme files (atomically, and nothing
  when the wood is already right) and never touches REAPER, its other
  themes, scripts, effects, menu colours or `reaper.ini`. When REAPER is
  running, a notification says that REAPER shows the new wood the next
  time the theme is loaded or after a restart. Exit status 0 when there is
  nothing to do (no REAPER, no NIRUX Studio Wood), so the hook is quiet on
  computers without REAPER.
- NIRUX Studio Wood in a local Reapertips layout: the wood no longer
  covers the layout's own elements. The master strip had a cheek on both
  sides, and the left one lay under the master meter's scale, the volume
  value and the menu button, which that layout places at the strip's left
  edge. Now the master strip has one narrow cheek (5 px at 100 %, scaled at
  150 and 200 %) on its right side only, in the margin the layout leaves
  free. The layout shows no name field in the mixer, so the rail never
  showed: it now runs at the top of the track number field, right under
  the name, in the part the layout keeps fixed, and a selected strip's
  number chip sits below it. The layout's own name field picture is no
  longer changed. The NIRUX layout and the other versions are unchanged
  (built byte for byte the same as 0.4.0).

## 0.4.0 (2026-12-17)

- NIRUX Studio Wood, a fourth version of the theme: NIRUX Studio (flat,
  matte and calm, unchanged) with a little wood, like the wooden cheeks of
  the NIRUX AUDIO plugins. Narrow wood cheeks at both ends of the
  transport, cheeks on both sides of the master strip in the mixer (the
  end of a console) and a thin wood rail under the name of each mixer
  strip. No wood on buttons, knobs, meters, the toolbar, the MIDI editor or
  the arrange view, and none on the track panels, whose left edge is the
  track colour.
- The wood is the plugins' own: drawn by the NIRUX AUDIO kit's cheek
  engine, and walnut or ebony as the plugins' `cheeks` setting says
  (`~/.config/nirux-audio/config.toml`, also in NIRUSETTINGS). With
  `cheeks = "off"` NIRUX Studio Wood is drawn exactly like NIRUX Studio.
  `--wood walnut|ebony|off` chooses for one build or install.
- REAPER stretches its pictures, so the wood is straight grain that runs
  the way a part is stretched, with no knots or screws: the cheeks run
  down, the rail runs along. In the NIRUX layout the transport keeps a
  cheek's width free at each end and the master strip is two cheeks
  wider, at 100, 150 and 200 %. In a local Reapertips layout every element
  stays where it is; the wood goes only where the layout's pictures leave
  room for it.
- `--variant studio-wood`; `--variant all` (the default of `build` and
  `install`, and so of the NIRUX theme hook) builds all four versions.
  `install` also writes `NIRUX Studio Wood.ReaperThemeZip` and the script
  "NIRUX - Load NIRUX Studio Wood theme"; `status` shows the variant;
  `uninstall.sh` removes it.
- Built with the NIRUX AUDIO kit 0.26.0 (was 0.8.0). The NIRUX, Vintage
  and Studio themes are byte for byte the same as in 0.3.2.

## 0.3.2 (2026-12-07)

- Releases also publish the program as a separate asset
  with `SHA256SUMS` over every asset and a `nirux-app` descriptor, so
  NIRUX can stage the app into a program generation and update it with
  zstd deltas. The prebuilt bundle and its `.sha256` are still published
  for older NIRUX installers; `tools/bundle.sh` builds and checks both and
  packs the bundle with normalised file modes.

## 0.3.1 (2026-12-02)

- Every release now carries a prebuilt x86_64 Linux bundle,
  `nirux-reapertheme-VERSION-x86_64-linux.tar.gz` with its `.sha256`. It is built on
  Debian 12 and needs glibc 2.36 or newer (Debian 12 and 13, Arch, Void
  glibc). NIRUX installs it in seconds instead of building with cargo.
- `./install.sh --prebuilt DIR` installs an unpacked bundle after checking
  every file against its MANIFEST, with the same files and steps as before.
  Plain `./install.sh` still builds from source.
- `tools/bundle.sh` makes the bundle; the release workflow runs it for
  every tag.

## 0.3.0 (2026-11-30)

- NIRUX Studio, a third version of the theme: modern, flat and calm, in
  the colours of your NIRUX theme. Matte tonal layers instead of brushed
  metal, small rounded corners and one pixel separators instead of bevels,
  smooth line icons and Noto Sans labels instead of the retro pixel font.
  Slim opaque channel strips with the track colour as a slim stripe (left
  in the track panel, on top in the mixer); a selected track gets a wider
  stripe, a fine accent line and a soft accent tint. Flat buttons that are
  filled when on: the accent, yellow for solo, orange for mute, red for
  record. Thin meters with REAPER's smooth green, yellow and red gradient
  and a one pixel peak line; flat fader caps with an accent line; small
  round knobs with an accent arc. The transport, toolbar, ruler, envelope
  lanes, item headers, MIDI editor and scrollbars follow the same style,
  in dark and light NIRUX themes, in the NIRUX layout and in a local
  Reapertips layout.
- `--variant studio`; `--variant all` (the default of `build` and
  `install`, and so of the NIRUX theme hook) builds all three versions.
  `install` also writes `NIRUX Studio.ReaperThemeZip` and the script
  "NIRUX - Load NIRUX Studio theme"; `status` shows the variant;
  `uninstall.sh` removes it. The variant names `modern` and `both` are
  gone (use `standard` and `all`).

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
