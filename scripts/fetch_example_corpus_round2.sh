#!/usr/bin/env bash
# Round 2 of the example corpus: HDI/flex construction, multi-format interchange,
# Eagle-format boards. Run after scripts/fetch_example_corpus.sh.
# Same contract: depth-1 sparse clones into examples/corpus/downloads/<cat>/<project>,
# recorded in FETCH_MANIFEST_ROUND2.tsv. Failures are logged, not fatal.
set -u
ROOT="${1:-examples/corpus/downloads}"
mkdir -p "$ROOT"
LOG="$ROOT/FETCH_MANIFEST_ROUND2.tsv"
printf 'category\tproject\turl\tcommit\tstatus\n' > "$LOG.tmp"
record() { printf '%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" "$5" >> "$LOG.tmp"; }

clone_sparse() {
  local cat="$1" name="$2" url="$3"; shift 3
  local dest="$ROOT/$cat/$name"
  if [ -d "$dest/.git" ]; then
    git -C "$dest" pull --ff-only >/dev/null 2>&1 || true
  elif [ ! -d "$dest" ]; then
    mkdir -p "$(dirname "$dest")"
    if [ $# -eq 0 ]; then
      git clone --depth 1 --filter=blob:none "$url" "$dest" >/dev/null 2>&1
    else
      git clone --depth 1 --filter=blob:none --sparse "$url" "$dest" >/dev/null 2>&1 \
        && git -C "$dest" sparse-checkout set "$@" >>"$LOG.tmp.log" 2>&1
    fi
    if [ ! -d "$dest/.git" ]; then
      rm -rf "$dest"
      git clone --depth 1 "$url" "$dest" >/dev/null 2>&1
      [ $# -gt 0 ] && [ -d "$dest/.git" ] && git -C "$dest" sparse-checkout set "$@" >>"$LOG.tmp.log" 2>&1
    fi
  fi
  if [ -d "$dest/.git" ]; then
    record "$cat" "$name" "$url" "$(git -C "$dest" rev-parse HEAD 2>/dev/null)" OK
    echo "OK   $cat/$name"
  else
    record "$cat" "$name" "$url" "" FAILED
    echo "FAIL $cat/$name ($url)"
  fi
}

# --- 10: HDI / flex / rigid-flex / blind+buried via construction ---
clone_sparse 10_hdi_flex stm32h7-hdi-devboard https://github.com/mantisea12/stm32_devboard.git
clone_sparse 10_hdi_flex OpenMuscle-FlexGrid https://github.com/Open-Muscle/OpenMuscle-FlexGrid.git
clone_sparse 10_hdi_flex onion-ring https://github.com/oniondas/Onion-Ring.git hardware
clone_sparse 10_hdi_flex kicad-blind-buried-vias https://github.com/leoheck/kicad-blind-burried-vias.git

# --- 11: multi-format interchange (KiCad/Altium binary+ASCII/Allegro/ODB++/IPC-2581/EDIF/Eagle) ---
clone_sparse 11_multi_format agni-samples https://github.com/panyam/agni-samples.git boards altium allegro cadence odb remote revisions
clone_sparse 11_multi_format ubo-pcb https://github.com/ubopod/ubo-pcb.git boards
clone_sparse 02_smd_2layer OpenSprinkler-Hardware https://github.com/OpenSprinkler/OpenSprinkler-Hardware.git
clone_sparse 02_smd_2layer sparkfun-tmag5273 https://github.com/sparkfun/SparkFun_Qwiic_Hall_Effect_Sensor_TMAG5273.git Hardware docs

find "$ROOT" -path '*/.git' -prune -o \( -iname '*.stp' -o -iname '*.step' \) -print -delete 2>/dev/null | head -n 5 >/dev/null
mv "$LOG.tmp" "$LOG"
echo "--- manifest: $LOG ---"; cat "$LOG"
