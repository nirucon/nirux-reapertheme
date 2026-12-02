#!/usr/bin/env bash
# NIRUX REAPER theme installer: builds nirux-reapertheme from this source
# tree with cargo, installs the command in ~/.local/bin and puts the NIRUX
# theme for your current NIRUX theme into REAPER's ColorThemes
# (~/.config/REAPER and the portable ~/.local/opt/reaper, each that has a
# reaper.ini). Other themes are never changed.
#
#   ./install.sh            install cargo if it is missing (asks first), build
#                           and install
#   ./install.sh --yes      install missing packages without asking
#   ./install.sh --no-deps  never install system packages
#   ./install.sh --prebuilt DIR
#                           install a release bundle instead of building
#                           (no cargo needed; NIRUX does this)
#   ./install.sh --apply    also make the NIRUX theme REAPER's theme (only
#                           while REAPER is closed; reaper.ini is backed up)
#
# Build packages per distribution (installed with sudo when missing):
#   Debian/Ubuntu: cargo   Arch: rust   Void: cargo
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
BIN="$HOME/.local/bin"
B=$'\033[1m'; G=$'\033[32m'; Y=$'\033[33m'; R=$'\033[31m'; N=$'\033[0m'

# ./install.sh --prebuilt DIR installs the programs of a release bundle (the
# GitHub release asset nirux-reapertheme-VERSION-x86_64-linux.tar.gz, made by
# tools/bundle.sh) instead of building them: no cargo is needed. Every file
# must match the bundle's MANIFEST and the bundle must be this version, or
# nothing is installed.
prebuilt_check() {
  local d=$1 m=$1/MANIFEST kind sum path f listed=$'\n'
  prebuilt_fail() { printf "%sERROR%s %s\n" "$R" "$N" "$*"; exit 1; }
  [[ -f $m ]] || prebuilt_fail "$d is not a prebuilt bundle (no MANIFEST)."
  [[ $(awk '$1 == "name" {print $2}' "$m") == nirux-reapertheme && $(awk '$1 == "version" {print $2}' "$m") == "$VERSION" ]] ||
    prebuilt_fail "$d is not nirux-reapertheme $VERSION."
  [[ $(awk '$1 == "arch" {print $2}' "$m") == "$(uname -m)" ]] || prebuilt_fail "$d is built for another architecture."
  while read -r kind sum path; do
    [[ $kind == sha256 ]] || continue
    [[ $path != /* && $path != *..* && -f $d/$path && ! -L $d/$path ]] || prebuilt_fail "$path is missing from the bundle."
    [[ $(sha256sum "$d/$path" | awk '{print $1}') == "$sum" ]] || prebuilt_fail "checksum mismatch for $path; nothing installed."
    listed+="$path"$'\n'
  done < "$m"
  while IFS= read -r f; do
    [[ $listed == *$'\n'"$f"$'\n'* ]] || prebuilt_fail "$f is not in the bundle's MANIFEST; nothing installed."
  done < <(cd "$d" && find prebuilt ! -type d)
}

ASSUME_YES=0
DEPS=1
APPLY=()
[[ ${NIRUX_ASSUME_YES:-0} == 1 ]] && ASSUME_YES=1
PREBUILT=""
while [[ $# -gt 0 ]]; do
  arg=$1; shift
  case "$arg" in
    -y|--yes) ASSUME_YES=1 ;;
    --no-deps) DEPS=0 ;;
    --apply) APPLY=(--apply) ;;
    --prebuilt) PREBUILT=${1:?--prebuilt needs the unpacked bundle folder}; shift ;;
    --prebuilt=*) PREBUILT=${arg#--prebuilt=} ;;
    -h|--help) sed -n '2,19p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) printf "%sERROR%s unknown option: %s (try --help)\n" "$R" "$N" "$arg"; exit 2 ;;
  esac
done
[[ $(id -u) != 0 ]] || { echo "Run ./install.sh as your own user, not root." >&2; exit 1; }

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
HOW="built from source"
if [[ -n $PREBUILT ]]; then
  [[ $PREBUILT == /* ]] || PREBUILT="$OLDPWD/$PREBUILT"
  HOW=prebuilt
fi
printf "%sNIRUX REAPER theme %s%s: $HOW\n\n" "$B" "$VERSION" "$N"

if [[ -n $PREBUILT ]]; then
  prebuilt_check "$PREBUILT"
  OUT="$PREBUILT/prebuilt/nirux-reapertheme"
else
  # A rustup toolchain in ~/.cargo/bin counts too.
  [[ -x "$HOME/.cargo/bin/cargo" ]] && export PATH="$PATH:$HOME/.cargo/bin"

  OS_ID=unknown; OS_LIKE=""
  if [[ -r /etc/os-release ]]; then
    OS_ID="$(sed -n 's/^ID=//p' /etc/os-release | tr -d '"')"
    OS_LIKE=" $(sed -n 's/^ID_LIKE=//p' /etc/os-release | tr -d '"') "
  fi
  if [[ "$OS_ID" =~ ^(arch|omarchy|cachyos|endeavouros|manjaro)$ ]] || [[ "$OS_LIKE" == *" arch "* ]]; then PM=pacman
  elif [[ "$OS_ID" =~ ^(void|voidlinux)$ ]]; then PM=xbps
  elif [[ "$OS_ID" =~ ^(debian|ubuntu|linuxmint|pop)$ ]] || [[ "$OS_LIKE" == *" debian "* ]] || [[ "$OS_LIKE" == *" ubuntu "* ]]; then PM=apt
  else PM=unknown
  fi
  if [[ $PM == unknown ]]; then
    if command -v xbps-install >/dev/null 2>&1; then PM=xbps
    elif command -v pacman >/dev/null 2>&1; then PM=pacman
    elif command -v apt-get >/dev/null 2>&1; then PM=apt
    fi
  fi

  if ! command -v cargo >/dev/null 2>&1; then
    case $PM in pacman) pkg=rust ;; apt|xbps) pkg=cargo ;; *) pkg="" ;; esac
    printf "DEPENDENCIES (to build)\n  %s•%s %s\n" "$Y" "$N" "${pkg:-cargo}"
    if [[ $DEPS == 0 || -z $pkg ]]; then
      printf "\n%sMissing:%s cargo. Install Rust 1.85 or newer, then run ./install.sh again.\n" "$R" "$N"
      exit 1
    fi
    if [[ $ASSUME_YES == 0 ]]; then
      if [[ ! -t 0 ]]; then
        printf "%sCargo is missing and there is no terminal to ask for permission.%s\nRun in a terminal, or with --yes.\n" "$R" "$N"
        exit 1
      fi
      printf "\nInstall it with sudo? [Y/n] "
      read -r ans
      [[ ${ans:-Y} =~ ^[Yy]$ ]] || { printf "Installation cancelled.\n"; exit 1; }
    fi
    case $PM in
      pacman) sudo pacman -S --needed --noconfirm "$pkg" ;;
      xbps) sudo xbps-install -Sy "$pkg" ;;
      apt) sudo apt-get update; sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y "$pkg" ;;
    esac
    hash -r
  fi

  rust_ver="$( (rustc --version 2>/dev/null || true) | awk '{print $2}')"
  if [[ -z $rust_ver ]] || [[ "$(printf '%s\n%s\n' 1.85.0 "$rust_ver" | sort -V | head -1)" != 1.85.0 ]]; then
    printf "%sERROR%s Rust 1.85 or newer is needed (found %s). Update it (rustup update) or the distribution's cargo.\n" "$R" "$N" "${rust_ver:-none}"
    exit 1
  fi

  printf "Building nirux-reapertheme %s with Rust %s…\n" "$VERSION" "$rust_ver"
  cargo build --release --locked
  OUT="${CARGO_TARGET_DIR:-$ROOT/target}/release/nirux-reapertheme"
fi

mkdir -p "$BIN"
cp "$OUT" "$BIN/.nirux-reapertheme.new.$$"
chmod 0755 "$BIN/.nirux-reapertheme.new.$$"
mv -f "$BIN/.nirux-reapertheme.new.$$" "$BIN/nirux-reapertheme"
"$BIN/nirux-reapertheme" --version | grep -qx "nirux-reapertheme $VERSION" || { printf "%sERROR%s the nirux-reapertheme command does not run.\n" "$R" "$N"; exit 1; }
printf "%s✓%s Installed %s\n" "$G" "$N" "$BIN/nirux-reapertheme"

found=0
for r in "${XDG_CONFIG_HOME:-$HOME/.config}/REAPER" "$HOME/.local/opt/reaper"; do
  [[ -f "$r/reaper.ini" ]] && found=1
done
if [[ $found == 1 ]]; then
  "$BIN/nirux-reapertheme" install --theme current "${APPLY[@]}"
  printf "\nThe theme follows your NIRUX theme: run %snirux-reapertheme install%s after a\ntheme change (NIRUX does it for you when its theme hook calls it).\n" "$B" "$N"
else
  printf "%s!%s REAPER was not found (no reaper.ini). Start REAPER once, then run:\n  nirux-reapertheme install\n" "$Y" "$N"
fi
