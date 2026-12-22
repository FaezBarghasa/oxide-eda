#!/usr/bin/env python3
"""Phase 8.1 — matched-state parity drive.

Captures the eight Oxide states that the Altium parity gate compares,
under Xvfb (no WM: every input targets the window explicitly with
`--window`, and the newest match wins because stale instances from
earlier runs stack at the same position).

States (each → shots-final/<state>.png):
  coldstart    boot with no document (fresh config)
  projects     Projects panel over an opened .PrjPcb
  pcb          PCB editor with LcdKey2V1.PcbDoc open
  schematic    SCH editor with LcdKey2V1.SchDoc open
  view3d       3D layout mode (Ctrl+Alt+3)
  f1_overlay   keyboard-shortcuts overlay (F1)
  find_similar Find Similar Objects dialog (click pivot + Shift+F)
  routing      routing Active Bar chips armed (Ctrl+W wire tool)

Run:  python3 scripts/parity_drive.py [outdir]
Then: python3 scripts/parity_gate.py [shotsdir]
"""
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/opencode/altium-parity/shots-final"
SHOT = OUT
BIN = os.path.join(ROOT, "target/debug/oxide")
EXAMPLES = os.path.join(ROOT, "examples/General_LCD(faez)")
PCBDOC = os.path.join(EXAMPLES, "LcdKey2V1.PcbDoc")
SCHDOC = os.path.join(EXAMPLES, "LcdKey2V1.SchDoc")
PRJPcb = os.path.join(EXAMPLES, "General_LCD(faez).PrjPcb")

# Xvfb-only env: winit must pick the X11 backend, not the user's
# Wayland session (leaked WAYLAND_DISPLAY sends the window to the
# desktop session and the :99 capture stays black).
ENV = {k: v for k, v in os.environ.items() if k != "WAYLAND_DISPLAY"}
ENV["DISPLAY"] = ":99"
ENV.pop("XDG_SESSION_TYPE", None)


def run(cmd, **kw):
    return subprocess.run(cmd, shell=isinstance(cmd, str), env=ENV, **kw)


def shot(name):
    out = f"{SHOT}/{name}.png"
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
         "-video_size", "1920x1400", "-framerate", "30",
         "-i", ":99", "-frames:v", "1", out],
        check=True, env=ENV)
    print("  shot", name)
    return out


def launch(arg=None, settle=10.0):
    """Start oxide, wait for its window, focus it, return (proc, wid)."""
    cmd = [BIN] + ([arg] if arg else [])
    proc = subprocess.Popen(cmd, env=ENV, stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL)
    time.sleep(settle)
    wid = None
    for pat in ("LcdKey", "General_LCD", "Oxide"):
        r = run(f'xdotool search --name "{pat}"', capture_output=True)
        if r.stdout.strip():
            # Newest window wins (stale instances stack at 0,0).
            wid = r.stdout.strip().splitlines()[-1].decode()
            break
    if wid is None:
        proc.kill()
        raise SystemExit(f"NO WINDOW after launch {arg!r}")
    run(f"xdotool windowfocus {wid}")
    return proc, wid


def key(wid, *spec):
    run(f"xdotool key --window {wid} {' '.join(spec)}")


def main():
    os.makedirs(SHOT, exist_ok=True)
    if not run("pgrep -x Xvfb", capture_output=True).stdout.strip():
        subprocess.Popen(["Xvfb", ":99", "-screen", "0", "1920x1400x24"],
                         env=ENV, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
        time.sleep(2)

    # ── coldstart: no document at all ──
    proc, wid = launch(None)
    shot("coldstart")
    proc.kill()
    time.sleep(1)

    # ── pcb session: pcb → view3d → f1 → find_similar → routing ──
    proc, wid = launch(PCBDOC)
    shot("pcb")
    key(wid, "ctrl+alt+3")          # 3D layout mode
    time.sleep(2)
    shot("view3d")
    key(wid, "ctrl+alt+2")          # back to 2D
    time.sleep(1)
    key(wid, "F1")                  # keyboard-shortcuts overlay
    time.sleep(1)
    shot("f1_overlay")
    key(wid, "Escape")
    time.sleep(0.5)
    run(f"xdotool mousemove 960 700 click --window {wid} 1")
    time.sleep(1)
    key(wid, "shift+f")             # Find Similar Objects dialog
    time.sleep(1.5)
    shot("find_similar")
    key(wid, "Escape")
    time.sleep(0.5)
    key(wid, "ctrl+w")              # arm the Wire tool → routing chips
    time.sleep(1)
    shot("routing")
    proc.kill()
    time.sleep(1)

    # ── projects: .PrjPcb in the Projects panel ──
    proc, wid = launch(PRJPcb)
    shot("projects")
    proc.kill()
    time.sleep(1)

    # ── schematic: .SchDoc editor ──
    proc, wid = launch(SCHDOC)
    shot("schematic")
    proc.kill()

    print("drive done →", SHOT)


if __name__ == "__main__":
    main()