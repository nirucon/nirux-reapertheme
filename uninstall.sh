#!/usr/bin/env bash
# Remove the nirux-reapertheme command, the NIRUX themes it made and its
# loader script from REAPER (~/.config/REAPER and ~/.local/opt/reaper).
#
#   ./uninstall.sh   remove them; other themes and reaper.ini stay as they are
#
# If REAPER's current theme is a NIRUX theme, REAPER falls back to its
# default theme at the next start; choose another in Options > Themes.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
: "$ROOT"

for r in "$CONFIG/REAPER" "$HOME/.local/opt/reaper"; do
  [[ -d "$r" ]] || continue
  for f in "$r/ColorThemes/NIRUX.ReaperThemeZip" "$r/ColorThemes/NIRUX ("*").ReaperThemeZip"; do
    [[ -f "$f" ]] && rm -f "$f"
  done
  rm -f "$r/Scripts/NIRUX/NIRUX - Load NIRUX theme.lua"
  rmdir "$r/Scripts/NIRUX" 2>/dev/null || true
  rm -f "$r/reaper.ini.nirux-reapertheme.bak"
done
rm -f "$HOME/.local/bin/nirux-reapertheme"
printf "Removed nirux-reapertheme and the NIRUX REAPER themes.\n"
