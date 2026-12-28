#!/usr/bin/env bash
# Fetch a varied open-hardware EDA corpus into examples/corpus/downloads/<category>/<project>
# (examples/ is gitignored: bulky boards stay local; scripts/transcribe_example_corpus.py
#  produces the tracked catalog). Idempotent: existing clones are pulled, failures logged.
set -u
ROOT="${1:-examples/corpus/downloads}"
mkdir -p "$ROOT"
LOG="$ROOT/FETCH_MANIFEST.tsv"
printf 'category\tproject\turl\tcommit\tstatus\n' > "$LOG.tmp"

record() { printf '%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" "$5" >> "$LOG.tmp"; }

# clone_sparse <cat> <name> <url> <sparse-pattern...>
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
    # blob:none lazy-fetch fails on some repos (observed: antmicro/*-tester) -> plain retry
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

# --- KiCad official demos (one sparse clone, then per-project copies w/o heavy 3D) ---
DEMOS="$ROOT/_src/kicad-source-mirror"
if [ ! -d "$DEMOS/.git" ]; then
  mkdir -p "$(dirname "$DEMOS")"
  git clone --depth 1 --filter=blob:none --sparse https://github.com/KiCad/kicad-source-mirror.git "$DEMOS" >/dev/null 2>&1 \
    && git -C "$DEMOS" sparse-checkout set demos >>"$LOG.tmp.log" 2>&1
fi
copy_demo() { # <category> <demo-dir> <what-it-is>
  local cat="$1" d="$2" dest="$ROOT/$1/$2"
  if [ -d "$DEMOS/demos/$d" ]; then
    mkdir -p "$dest"
    cp -r "$DEMOS/demos/$d/." "$dest/" 2>/dev/null
    find "$dest" \( -iname '*.stp' -o -iname '*.step' -o -iname '*.wrl' -o -iname '*.wings' \) -delete 2>/dev/null
    record "$cat" "$d" "https://github.com/KiCad/kicad-source-mirror/tree/master/demos/$d ($(git -C "$DEMOS" rev-parse HEAD 2>/dev/null))" "" OK
    echo "OK   $cat/$d (kicad-demo)"
  else
    record "$cat" "$d" "https://github.com/KiCad/kicad-source-mirror/tree/master/demos/$d" "" MISSING-UPSTREAM
    echo "MISS $cat/$d"
  fi
}
copy_demo 01_simple_dip_tht pic_programmer "DIP40 PIC programmer, THT"
copy_demo 01_simple_dip_tht ecc83 "tube ECC83, THT"
copy_demo 01_simple_dip_tht interf_u "simple interface board"
copy_demo 02_smd_2layer microwave "RF/microwave 2-layer SMD"
copy_demo 03_smd_4layer_mcu_rf complex_hierarchy "audio amp, hierarchical SMD"
copy_demo 03_smd_4layer_mcu_rf multichannel "multichannel mixer SMD"
copy_demo 03_smd_4layer_mcu_rf royalblue54L_feather "nRF54L feather, MCU+radio SMD"
copy_demo 03_smd_4layer_mcu_rf stickhub "ESP32 stick hub SMD"
copy_demo 03_smd_4layer_mcu_rf openair-max "ESP32-C6 solar/air board"
copy_demo 04_fpga_ddr kit-dev-coldfire-xilinx_5213 "ColdFire+Xilinx FPGA dev board"
copy_demo 04_fpga_ddr "sonde xilinx" "Xilinx FPGA sondage board"
copy_demo 04_fpga_ddr video "FPGA video board"
copy_demo 06_sbc_soc_multilayer cm5_minima "Raspberry Pi CM5 carrier"
copy_demo 06_sbc_soc_multilayer jetson-agx-thor-baseboard "Jetson AGX Thor carrier"
copy_demo 06_sbc_soc_multilayer tiny_tapeout "RP2040 Tiny Tapeout demo board (also DAC/ASIC)"
copy_demo 07_spice simulation "KiCad simulator examples"
copy_demo 07_spice vme-wren "VME WREN timing board (has sim sheets)"

# --- DDR5 FPGA testers (Antmicro, Apache-2.0) ---
clone_sparse 05_fpga_ddr5 antmicro-rdimm-ddr5-tester https://github.com/antmicro/rdimm-ddr5-tester.git
clone_sparse 05_fpga_ddr5 antmicro-sodimm-ddr5-tester https://github.com/antmicro/sodimm-ddr5-tester.git
clone_sparse 05_fpga_ddr5 antmicro-ddr5-testbed https://github.com/antmicro/ddr5-testbed.git

# --- DDR4 / LPDDR4 FPGA testers ---
clone_sparse 04_fpga_ddr antmicro-rdimm-ddr4-tester https://github.com/antmicro/rdimm-ddr4-tester.git
clone_sparse 04_fpga_ddr antmicro-lpddr4-test-board https://github.com/antmicro/lpddr4-test-board.git

# --- ECP5 / iCE40 FPGA boards (DDR3 on Logicbone/OrangeCrab-class boards) ---
clone_sparse 04_fpga_ddr oskirby-logicbone https://github.com/oskirby/logicbone.git
clone_sparse 04_fpga_ddr orangecrab-hardware https://github.com/orangecrab-fpga/orangecrab-hardware.git
clone_sparse 04_fpga_ddr butterstick-hardware https://github.com/butterstick-fpga/butterstick-hardware.git
clone_sparse 04_fpga_ddr glasgow https://github.com/GlasgowEmbedded/glasgow.git hardware/boards/glasgow/revC3 hardware/boards/glasgow/revD1 hardware/boards/test-jig

# --- SBC / SoC multi-layer ---
clone_sparse 06_sbc_soc_multilayer OLIMEX-A64-OLinuXino https://github.com/OLIMEX/OLINUXINO.git "HARDWARE/A64-OLinuXino/1. Latest hardware revision/A64-OLinuXino hardware revision H" "HARDWARE/A20-OLinuXino-LIME2"
clone_sparse 06_sbc_soc_multilayer beaglebone-black https://github.com/beagleboard/beaglebone-black.git
clone_sparse 06_sbc_soc_multilayer beagleplay https://github.com/beagleboard/beagleplay.git
clone_sparse 06_sbc_soc_multilayer hackrf https://github.com/greatscottgadgets/hackrf.git hardware
clone_sparse 06_sbc_soc_multilayer mnt-reform https://source.mnt.re/reform/reform.git

# --- SPICE simulation projects ---
clone_sparse 07_spice labtroll-KiCad-Simulations https://github.com/labtroll/KiCad-Simulations.git
clone_sparse 07_spice bobc-kicad-simulation-examples https://github.com/bobc/kicad-simulation-examples.git

# --- Thermal / power ---
clone_sparse 08_thermal_power FYTA https://github.com/anarthrous-eda/FYTA.git ExampleDesigns
clone_sparse 08_thermal_power KiTherm https://github.com/samerps/KiTherm.git

# Drop heavy 3D/STEP blobs from clones to keep the corpus focused on board/schematic data.
find "$ROOT" -path '*/.git' -prune -o \( -iname '*.stp' -o -iname '*.step' \) -print -delete 2>/dev/null | head -n 5 >/dev/null

mv "$LOG.tmp" "$LOG"
echo "--- manifest: $LOG ---"
cat "$LOG"
