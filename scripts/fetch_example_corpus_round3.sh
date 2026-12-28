#!/usr/bin/env bash
# Round 3: flexible/rigid-flex boards, capacitive-touch boards, and multi-board
# projects (pin-header stacks, mezzanine, FFC/FPC-cabled board sets).
# Run after scripts/fetch_example_corpus_round2.sh. Same contract as rounds 1-2.
set -u
ROOT="${1:-examples/corpus/downloads}"
mkdir -p "$ROOT"
LOG="$ROOT/FETCH_MANIFEST_ROUND3.tsv"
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

# --- 10: more flex / rigid-flex (pure flex adapters, wearable FPC sets) ---
clone_sparse 10_hdi_flex antmicro-alvium-flexible-csi-adapter https://github.com/antmicro/alvium-flexible-csi-adapter.git
clone_sparse 10_hdi_flex umbelt-hw https://github.com/cygann/umbelt-hw.git
clone_sparse 10_hdi_flex senswear-kicad https://github.com/HeyPCB/senswear-kicad.git boards
clone_sparse 10_hdi_flex smart-ring-rigidflex https://github.com/AbdullahUsayeed/SmartRingUsayeed.git

# --- 12: capacitive touch support boards (controllers + sensor breakouts) ---
clone_sparse 12_touch_support adafruit-mpr121 https://github.com/adafruit/Adafruit-MPR121-PCB.git
clone_sparse 12_touch_support adafruit-cap1188 https://github.com/adafruit/Adafruit-CAP1188-PCB.git
clone_sparse 12_touch_support adafruit-standalone-capsense https://github.com/adafruit/Adafruit-Standalone-Capacitive-Sensor-PCB.git
clone_sparse 12_touch_support sparkfun-mpr121-touch https://github.com/sparkfun/MPR121_Capacitive_Touch_Breakout.git
clone_sparse 12_touch_support sparkfun-at42qt1010-touch https://github.com/sparkfun/AT42QT1010_Capacitive_Touch_Breakout.git
clone_sparse 12_touch_support tpd-touchpad https://github.com/0x007E/tpd.git

# --- 13: multi-board projects (header stacks / mezzanine / cabled board sets) ---
clone_sparse 13_multiboard_connected stackable-6502 https://github.com/rweather/stackable-6502-computer.git kicad
clone_sparse 13_multiboard_connected stackflex https://github.com/M41T3/stackflex.git
clone_sparse 13_multiboard_connected 96boards-mezzanine-template https://github.com/96boards/96boards-kicad-mezzanine-template.git
clone_sparse 13_multiboard_connected calcumaker https://github.com/calcumaker/calcumaker.git hardware
clone_sparse 13_multiboard_connected kibot-1sch-2pcb-example https://github.com/INTI-CMNB/KiBot.git docs/1_SCH_2_part_PCBs
# SensWear (in 10_hdi_flex above) is also a multi-board FFC set; tagged at transcription.

mv "$LOG.tmp" "$LOG"
echo "--- manifest: $LOG ---"; cat "$LOG"
