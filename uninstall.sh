#!/usr/bin/env bash
# Remove the nirux-reapertheme command and what it put into REAPER
# (~/.config/REAPER and ~/.local/opt/reaper): the NIRUX, NIRUX Vintage,
# NIRUX Studio and NIRUX Studio Wood themes, the NIRUVU meter, the NIRUX scripts and the NIRUX colours of
# menus and dialogs (libSwell-user.colortheme; a file of your own that
# install backed up is put back).
#
#   ./uninstall.sh   remove them; other themes and reaper.ini stay as they are
#
# If REAPER's current theme is a NIRUX theme, REAPER falls back to its
# default theme at the next start; choose another in Options > Themes.
# Projects that use NIRUVU show it as a missing effect until you remove it
# from them (or install again).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
: "$ROOT"
MARK="; made by nirux-reapertheme"

for r in "$CONFIG/REAPER" "$HOME/.local/opt/reaper"; do
  [[ -d "$r" ]] || continue
  for f in "$r/ColorThemes/NIRUX.ReaperThemeZip" "$r/ColorThemes/NIRUX ("*").ReaperThemeZip" \
           "$r/ColorThemes/NIRUX Vintage.ReaperThemeZip" "$r/ColorThemes/NIRUX Vintage ("*").ReaperThemeZip" \
           "$r/ColorThemes/NIRUX Studio.ReaperThemeZip" "$r/ColorThemes/NIRUX Studio ("*").ReaperThemeZip" \
           "$r/ColorThemes/NIRUX Studio Wood.ReaperThemeZip" "$r/ColorThemes/NIRUX Studio Wood ("*").ReaperThemeZip"; do
    [[ -f "$f" ]] && rm -f "$f"
  done
  for s in "NIRUX - Load NIRUX theme.lua" "NIRUX - Load NIRUX Vintage theme.lua" \
           "NIRUX - Load NIRUX Studio theme.lua" "NIRUX - Load NIRUX Studio Wood theme.lua" \
           "NIRUX - Toggle NIRUVU on selected tracks.lua" "NIRUX - Add NIRUVU to all tracks.lua" \
           "NIRUX - Remove NIRUVU from all tracks.lua"; do
    rm -f "$r/Scripts/NIRUX/$s"
  done
  rmdir "$r/Scripts/NIRUX" 2>/dev/null || true
  rm -f "$r/Effects/NIRUX/niruvu.jsfx"
  rmdir "$r/Effects/NIRUX" 2>/dev/null || true
  rm -f "$r/reaper.ini.nirux-reapertheme.bak"
  sw="$r/libSwell-user.colortheme"
  bak="$r/libSwell-user.colortheme.nirux-reapertheme.bak"
  if [[ -f "$sw" ]] && [[ "$(head -c ${#MARK} "$sw")" == "$MARK" ]]; then
    rm -f "$sw"
  fi
  if [[ -f "$bak" ]]; then
    if [[ -e "$sw" ]]; then
      printf "Kept %s (your own) and its older backup %s.\n" "$sw" "$bak"
    else
      mv "$bak" "$sw"
      printf "Put your own %s back.\n" "$sw"
    fi
  fi
done
rm -f "$HOME/.local/bin/nirux-reapertheme"
printf "Removed nirux-reapertheme, the NIRUX REAPER themes, NIRUVU and the NIRUX scripts.\n"
