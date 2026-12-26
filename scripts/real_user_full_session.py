#!/usr/bin/env python3
"""Full real-user GUI session for Oxide-EDA — 2026-12-22 re-run.

Sessions A–E replay the verified parity-audit drive (cold start, Altium
project, KiCad project, feature deep-dive, S1–S4 new features); Session F
adds the surfaces the audit left unverified: Altium library imports
(.PcbLib/.SchLib), native primitive editors (.snxfpt/.snxsym), PDF print
preview, Design/View menu hovers, the jetson stress board, and the
Projects-panel recent-files one-click reopen.

Every shot is probed for unique-colour count (black-frame detector).
Shots → .context/real-user-shots/ · composites → .context/parity-composites/
"""
import hashlib
import os
import subprocess
import sys
import time
from pathlib import Path
from PIL import Image

ROOT = "/home/jrad/RustroverProjects/oxide-eda"
OUT = f"{ROOT}/.context/fresh"
COMP = f"{ROOT}/.context/parity-composites"
BIN = f"{ROOT}/target/debug/oxide"
EXAMPLES = f"{ROOT}/examples/General_LCD(faez)"
PRJPcb = f"{EXAMPLES}/General_LCD(faez).PrjPcb"
PCBDOC = f"{EXAMPLES}/LcdKey2V1.PcbDoc"
SCHDOC = f"{EXAMPLES}/LcdKey2V1.SchDoc"
KICAD = f"{ROOT}/reference/kicad-source-mirror/demos"
PIC_PCB = f"{KICAD}/pic_programmer/pic_programmer.kicad_pcb"
PIC_SCH = f"{KICAD}/pic_programmer/pic_programmer.kicad_sch"
PIC_PRO = f"{KICAD}/pic_programmer/pic_programmer.kicad_pro"
MIX_PCB = f"{KICAD}/multichannel/multichannel_mixer.kicad_pcb"
MIX_SCH = f"{KICAD}/multichannel/multichannel_mixer.kicad_sch"
JETSON = "/usr/share/kicad/demos/jetson-agx-thor-baseboard/jetson-agx-thor-baseboard.kicad_pcb"

ENV = {k: v for k, v in os.environ.items() if k != "WAYLAND_DISPLAY"}
ENV["DISPLAY"] = ":99"
ENV.pop("XDG_SESSION_TYPE", None)

SHOT_NUM = [0]
RESULTS = []
LAST_SHOT_HASH = [None]
DUPLICATE_SHOTS = []


def run(cmd, **kw):
    return subprocess.run(cmd, shell=isinstance(cmd, str), env=ENV,
                          capture_output=True, text=True, **kw)


def probe(path):
    """Unique-colour count over a 20-px grid of the 1400x900 window area."""
    im = Image.open(path).convert("RGB")
    colors = set()
    for y in range(0, min(900, im.height), 20):
        for x in range(0, min(1400, im.width), 20):
            colors.add(im.getpixel((x, y)))
    return len(colors)


def shot(name, allow_unchanged=False, region=None):
    SHOT_NUM[0] += 1
    out = f"{OUT}/{SHOT_NUM[0]:02d}-{name}.png"
    if region is not None:
        rx, ry, rw, rh = region
        video_size = f"{rw}x{rh}"
        grab_in = f":99+{rx},{ry}"
    else:
        video_size = "1400x900"
        grab_in = ":99+0,0"
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
         "-video_size", video_size, "-framerate", "30",
         "-i", grab_in, "-frames:v", "1", out],
        check=True, env=ENV)
    n = probe(out)
    digest = hashlib.sha256(Path(out).read_bytes()).hexdigest()
    RESULTS.append((SHOT_NUM[0], name, n))
    flag = "  <-- BLACK FRAME?" if n < 40 else ""
    if LAST_SHOT_HASH[0] == digest and not allow_unchanged:
        DUPLICATE_SHOTS.append((SHOT_NUM[0], name, digest[:12]))
        flag += f"  <-- FAIL: IDENTICAL FRAME ({digest[:12]})"
    LAST_SHOT_HASH[0] = digest
    print(f"  shot {out}  (uniq colours: {n}, sha256: {digest[:12]}){flag}")
    return out


def launch(arg=None, settle=10.0, patterns=None):
    cmd = [BIN] + ([arg] if arg else [])
    proc = subprocess.Popen(cmd, env=ENV, stdout=subprocess.DEVNULL,
                            stderr=subprocess.PIPE, stdin=subprocess.DEVNULL)
    time.sleep(settle)
    wid = None
    pats = patterns or ("LcdKey", "General_LCD", "pic_programmer",
                        "multichannel", "Oxide")
    for pat in pats:
        r = run(f'xdotool search --name "{pat}"')
        if r.stdout.strip():
            wid = r.stdout.strip().splitlines()[-1]
            break
    if wid is None:
        proc.kill()
        err = proc.stderr.read() if proc.stderr else ""
        raise SystemExit(f"NO WINDOW after launch {arg!r}\n{err[:2000]}")
    run(f"xdotool windowfocus {wid}")
    run(f"xdotool windowactivate {wid}")
    g = run(f"xdotool getwindowgeometry --shell {wid}").stdout
    kv = dict(line.split("=", 1) for line in g.strip().splitlines() if "=" in line)
    x, y = int(kv.get("X", 0)), int(kv.get("Y", 0))
    print(f"  window {wid} at ({x},{y})")
    return proc, wid, x, y


def key(wid, *spec, settle=0.8):
    run(f"xdotool key --window {wid} {' '.join(spec)}")
    time.sleep(settle)


def click(wid, x, y, button=1, settle=0.8):
    run(f"xdotool mousemove {x} {y} click --window {wid} {button}")
    time.sleep(settle)


def win_click(x, y, button=1, settle=0.8):
    run(f"xdotool mousemove {x} {y} click {button}")
    time.sleep(settle)


def main():
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(COMP, exist_ok=True)
    if not run("pgrep -x Xvfb").stdout.strip():
        subprocess.Popen(["Xvfb", ":99", "-screen", "0", "1920x1400x24"],
                         env=ENV, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
        time.sleep(2)
    only = sys.argv[1] if len(sys.argv) > 1 else None

    # ── Session A — cold start ──────────────────────────────────
    if only in (None, "a"):
        print("== Session A: cold start ==")
        proc, wid, wx, wy = launch(None, settle=10.0)
        shot("coldstart-welcome")
        key(wid, "alt+f")
        shot("altmenu-file")
        key(wid, "alt+e")
        shot("altmenu-edit")
        key(wid, "Escape")
        time.sleep(0.5)
        key(wid, "F1", settle=1.2)
        shot("f1-hotkeys-overlay")
        key(wid, "Escape")
        time.sleep(0.5)
        key(wid, "ctrl+k", settle=1.0)
        shot("command-palette")
        key(wid, "Escape")
        time.sleep(0.5)
        key(wid, "ctrl+comma", settle=1.2)
        shot("preferences")
        key(wid, "Escape")
        time.sleep(0.5)
        key(wid, "ctrl+o", settle=1.2)
        shot("open-file-picker")
        key(wid, "Escape")
        time.sleep(0.5)
        proc.kill()
        time.sleep(1)

    # ── Session B — Altium real project ─────────────────────────
    if only in (None, "b"):
        print("== Session B: Altium project ==")
        proc, wid, wx, wy = launch(PRJPcb, settle=10.0)
        shot("altium-prjpcb-project")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(PCBDOC, settle=10.0)
        shot("altium-pcbdoc-editor")
        key(wid, "ctrl+alt+3", settle=2.0)
        shot("pcb-3d-view")
        key(wid, "ctrl+alt+2", settle=1.0)
        key(wid, "ctrl+Home", settle=1.0)
        key(wid, "ctrl+w", settle=1.0)
        shot("routing-activebar-chips")
        key(wid, "Escape", settle=0.5)
        run(f"xdotool mousemove {wx+700} {wy+400} click --window {wid} 1")
        time.sleep(0.8)
        key(wid, "shift+f", settle=1.5)
        shot("find-similar-objects")
        key(wid, "Escape", settle=0.5)
        key(wid, "F9", settle=2.0)
        shot("drc-messages")
        run(f"xdotool mousemove {wx+700} {wy+400} click --window {wid} 3")
        time.sleep(1.0)
        shot("context-menu")
        key(wid, "Escape", settle=0.5)
        run(f"xdotool mousemove {wx+500} {wy+300} click --window {wid} 1")
        time.sleep(0.8)
        shot("selection-properties")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(SCHDOC, settle=10.0)
        shot("altium-schdoc-editor")
        key(wid, "F8", settle=2.0)
        shot("sch-erc")
        proc.kill()
        time.sleep(1)

    # ── Session C — KiCad real project ──────────────────────────
    if only in (None, "c"):
        print("== Session C: KiCad project ==")
        proc, wid, wx, wy = launch(PIC_PCB, settle=10.0,
                                   patterns=("pic_programmer", "Oxide"))
        shot("kicad-pcb-import")
        key(wid, "ctrl+Home", settle=1.0)
        shot("kicad-pcb-zoomfit")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(PIC_SCH, settle=10.0,
                                   patterns=("pic_programmer", "Oxide"))
        shot("kicad-sch-import")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(PIC_PRO, settle=10.0,
                                   patterns=("pic_programmer", "Oxide"))
        shot("kicad-pro-project")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(MIX_PCB, settle=12.0,
                                   patterns=("multichannel", "Oxide"))
        shot("kicad-multichannel-pcb")
        proc.kill()
        time.sleep(1)

        proc, wid, wx, wy = launch(MIX_SCH, settle=10.0,
                                   patterns=("multichannel", "Oxide"))
        shot("kicad-multichannel-sch")
        proc.kill()

    # ── Session D — feature deep-dive (KiCad PCB session) ──────
    if only in (None, "d"):
        print("== Session D: feature deep-dive ==")
        proc, wid, wx, wy = launch(PIC_PCB, settle=10.0,
                                   patterns=("pic_programmer", "Oxide"))
        key(wid, "ctrl+f", settle=1.2)
        shot("find-text")
        key(wid, "Escape", settle=0.5)
        key(wid, "ctrl+h", settle=1.2)
        shot("find-replace")
        key(wid, "Escape", settle=0.5)
        key(wid, "ctrl+m", settle=1.0)
        run(f"xdotool mousemove {wx+600} {wy+350} click --window {wid} 1")
        time.sleep(0.6)
        run(f"xdotool mousemove {wx+800} {wy+450} click --window {wid} 1")
        time.sleep(0.8)
        shot("measure-hud")
        key(wid, "Escape", settle=0.5)
        key(wid, "d r", settle=1.5)
        shot("rules-wizard")
        key(wid, "Escape", settle=0.5)
        key(wid, "r i", settle=1.5)
        shot("bom-report")
        key(wid, "Escape", settle=0.5)
        run(f"xdotool mousemove {wx+700} {wy+400}")
        time.sleep(0.3)
        for _ in range(3):
            run(f"xdotool click --window {wid} 4")
            time.sleep(0.3)
        shot("zoom-in-gesture")
        for _ in range(5):
            run(f"xdotool click --window {wid} 5")
            time.sleep(0.3)
        shot("zoom-out-gesture")
        run(f"xdotool mousemove {wx+700} {wy+400} mousedown 3 "
            f"mousemove {wx+900} {wy+500} mouseup 3")
        time.sleep(0.8)
        shot("pan-gesture")
        key(wid, "F4", settle=1.2)
        shot("floating-panels")
        key(wid, "F4", settle=0.8)
        key(wid, "F11", settle=1.0)
        shot("properties-panel-toggled")
        key(wid, "F11", settle=0.8)
        key(wid, "shift+e", settle=0.8)
        shot("hotspot-snap-indicator")
        key(wid, "g", settle=0.6)
        key(wid, "ctrl+s", settle=1.5)
        shot("after-save")
        key(wid, "alt+f", settle=0.8)
        shot("file-menu-before-exit")
        proc.kill()

    # ── Session E — S1–S4 new features ──────────────────────────
    if only in (None, "e"):
        print("== Session E: new features ==")
        proc, wid, wx, wy = launch(PCBDOC, settle=10.0)
        MENU_Y = 14
        roots = {"File": 133, "Edit": 175, "View": 217, "Place": 263,
                 "Route": 312, "Design": 365, "Tools": 419, "Window": 472,
                 "Help": 519}
        win_click(wx + roots["Route"], MENU_Y)
        time.sleep(0.8)
        shot("menu-route-open")
        win_click(wx + roots["Route"], MENU_Y + 150)
        time.sleep(1.2)
        shot("backdrill-stitch-messages")
        key(wid, "Escape")
        win_click(wx + roots["Design"], MENU_Y)
        time.sleep(0.8)
        shot("menu-design-open")
        win_click(wx + roots["Design"], MENU_Y + 128)
        time.sleep(1.2)
        shot("pcb-panel-splitplane-mode")
        win_click(wx + roots["Design"], MENU_Y)
        time.sleep(0.6)
        win_click(wx + roots["Design"], MENU_Y + 150)
        time.sleep(1.2)
        shot("panelize-messages")
        win_click(wx + roots["View"], MENU_Y)
        time.sleep(0.8)
        shot("menu-view-open")
        key(wid, "Escape")
        key(wid, "n")
        shot("negative-view")
        key(wid, "n")
        key(wid, "shift+t")
        shot("translucent-display")
        key(wid, "shift+t")
        key(wid, "r", settle=1.2)
        shot("merge-parallel-chip-after-timeout")
        key(wid, "r", settle=0.8)
        run(f"xdotool mousemove {wx+500} {wy+300} click --window {wid} 1")
        time.sleep(0.8)
        key(wid, "Right")
        key(wid, "Down")
        shot("arrow-nudge-selection")
        key(wid, "ctrl+Page_Up")
        shot("zoom-400")
        key(wid, "ctrl+w")
        time.sleep(0.5)
        key(wid, "4")
        key(wid, "6")
        key(wid, "9")
        shot("placement-state-chips")
        key(wid, "Escape")
        key(wid, "alt+F5")
        shot("maximized-editor")
        key(wid, "alt+F5")
        proc.kill()
        time.sleep(1)

    # ── Session F — libraries, primitive editors, exports, stress ─
    if only in (None, "f"):
        print("== Session F: libraries & deep surfaces ==")
        # Altium footprint library (.PcbLib) → Library Browser tab
        proc, wid, wx, wy = launch(f"{ROOT}/examples/Connectors.PcbLib",
                                   settle=10.0,
                                   patterns=("Connectors", "Oxide"))
        shot("altium-pcblib-import")
        proc.kill()
        time.sleep(1)

        # Altium symbol library (.SchLib)
        proc, wid, wx, wy = launch(
            f"{ROOT}/reference/kicad-source-mirror/qa/data/eeschema/plugins/altium/issue22943/mounting_holes.SchLib",
            settle=10.0, patterns=("mounting_holes", "Oxide"))
        shot("altium-schlib-import")
        proc.kill()
        time.sleep(1)

        # Native footprint editor (.snxfpt) + its 3D mode chord
        proc, wid, wx, wy = launch(
            f"{ROOT}/assets/stock-library/footprints/SOIC-8.oxfpt",
            settle=10.0, patterns=("SOIC-8", "Oxide"))
        shot("footprint-editor")
        key(wid, "3", settle=1.5)
        shot("footprint-editor-3d")
        proc.kill()
        time.sleep(1)

        # Native symbol editor (.snxsym)
        proc, wid, wx, wy = launch(
            f"{ROOT}/reference/signex/assets/stock-library/symbols/74HC02.snxsym",
            settle=10.0, patterns=("74HC02", "Oxide"))
        shot("symbol-editor")
        proc.kill()
        time.sleep(1)

        # PDF / print preview + Design/View menu hovers
        proc, wid, wx, wy = launch(PCBDOC, settle=10.0)
        key(wid, "ctrl+p", settle=2.0)
        shot("pdf-print-preview")
        key(wid, "Escape", settle=0.5)
        win_click(wx + 365, 14)   # Design root
        time.sleep(0.8)
        shot("menu-design-hover")
        key(wid, "Escape", settle=0.5)
        run(f"xdotool mousemove {wx+217} {wy+14}")   # View root (hover)
        time.sleep(0.8)
        shot("view-menu-hover")
        key(wid, "Escape", settle=0.5)
        proc.kill()
        time.sleep(1)

        # Stress board: jetson-agx-thor-baseboard (KiCad corpus bench board)
        proc, wid, wx, wy = launch(JETSON, settle=15.0,
                                   patterns=("jetson", "Oxide"))
        shot("kicad-jetson-stress-pcb")
        key(wid, "ctrl+Home", settle=1.0)
        shot("kicad-jetson-zoomfit")
        proc.kill()
        time.sleep(1)

        # Recent-files one-click reopen from the Projects empty state
        proc, wid, wx, wy = launch(None, settle=10.0)
        before = f"{OUT}/_before_recent.png"
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
             "-video_size", "1920x1400", "-framerate", "30",
             "-i", ":99", "-frames:v", "1", before], env=ENV)
        run(f"xdotool mousemove {wx+120} {wy+170} click --window {wid} 1")
        time.sleep(1.5)
        shot("recent-file-reopen")
        after = f"{OUT}/_after_recent.png"
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
             "-video_size", "1920x1400", "-framerate", "30",
             "-i", ":99", "-frames:v", "1", after], env=ENV)
        ia = Image.open(before).convert("RGB")
        ib = Image.open(after).convert("RGB")
        changed = sum(
            1 for y in range(0, 900, 16) for x in range(0, 1400, 16)
            if sum(abs(ia.getpixel((x, y))[c] - ib.getpixel((x, y))[c])
                   for c in range(3)) / 3 > 24)
        print(f"  recent-reopen block-diff cells changed: {changed}")
        proc.kill()

    # ── Composites vs Altium reference pictures ─────────────────
    PICS = Path(f"{ROOT}/reference/reference-pics")
    PAIRS = [
        ("01-coldstart-welcome.png",
         "design-environment__AD_Env_MainElements_DesignSpace_ADD.webp",
         "design-space"),
        ("02-altmenu-file.png",
         "design-environment__AD_Env_MainElements_MainMenus_ADD.webp",
         "main-menus"),
        ("08-altium-prjpcb-project.png",
         "creating-project-schematic-document__Tutorial_Pnl_Projects_ProjectCreated_AD25_0.webp",
         "projects-panel"),
        ("09-altium-pcbdoc-editor.png",
         "component-placement-routing-board__Tutorial_PCB_ComponentsPlaced_AD24.webp",
         "pcb-editor"),
        ("10-pcb-3d-view.png", "2D3DLayoutView2.webp", "3d-view"),
        ("12-find-similar-objects.png",
         "Dlg_Find_Similar_Objects_PCB_AD23.webp", "find-similar-dialog"),
        ("11-routing-activebar-chips.png",
         "ActiveBar_InteractiveRouting2.webp", "routing-active-bar"),
        ("16-altium-schdoc-editor.png",
         "capturing-schematic__Tutorial_SCH_Wired.webp", "sch-editor"),
        ("04-f1-hotkeys-overlay.png",
         "AcceleratorKeyEx-menucommand.webp", "f1-overlay"),
        ("15-selection-properties.png",
         "AD-Pnl_Properties-CompSource-unmanaged_20_1.webp",
         "properties-panel"),
        ("13-drc-messages.png", "AD-Pnl_Messages.webp", "messages-panel"),
        ("06-preferences.png", "PCBEditor_General_ADD.webp", "preferences"),
    ]
    WIN_W, WIN_H = 1400, 900
    GW, GH = 32, 20
    THRESH = 24

    def grid_distance(a, b):
        ia = a.resize((GW * 16, GH * 16))
        ib = b.resize((GW * 16, GH * 16))
        pa, pb = ia.load(), ib.load()
        total = 0
        over = 0
        for y in range(GH):
            for x in range(GW):
                d = sum(abs(pa[x * 16, y * 16][c] - pb[x * 16, y * 16][c])
                        for c in range(3)) / 3
                total += d
                if d > THRESH:
                    over += 1
        return total / (GW * GH) / 255 * 100, over

    print("== Composites ==")
    lines = ["| State | Grid dist | Cells>24 | Verdict |", "|---|---|---|---|"]
    for shot_name, ref_name, label in PAIRS:
        sp = Path(OUT) / shot_name
        _m = list(PICS.rglob(ref_name))
        rp = _m[0] if _m else PICS / ref_name
        if not sp.exists() or not rp.exists():
            lines.append(f"| {label} | — | — | missing {'shot' if not sp.exists() else 'ref'} |")
            continue
        oxide = Image.open(sp).convert("RGB").crop((0, 0, WIN_W, WIN_H))
        ad = Image.open(rp).convert("RGB")
        dist, over = grid_distance(oxide, ad)
        # side-by-side composite
        h = max(oxide.height, ad.height)
        comp = Image.new("RGB", (oxide.width + ad.width + 8, h), (20, 20, 20))
        comp.paste(oxide, (0, 0))
        comp.paste(ad, (oxide.width + 8, 0))
        comp.save(f"{COMP}/{label}_vs_AD.png")
        verdict = "close" if dist < 35 else ("content" if dist < 60 else "open")
        lines.append(f"| {label} | **{dist:.1f}** | {over} | {verdict} |")
        print(f"  {label}: dist {dist:.1f} cells>24 {over}")
    (Path(COMP) / "COMPARISON.md").write_text(
        "# Matched-state composites — Oxide vs Altium Designer (2026-12-22 re-run)\n\n"
        "Left = Oxide (window cropped from screen grab), right = AD reference.\n"
        "Grid distance: mean abs diff over a 32x20-block common grid, 0-100 scale.\n\n"
        + "\n".join(lines) + "\n")

    print("\n== Shot probe summary ==")
    for n, name, colors in RESULTS:
        print(f"  {n:02d} {name}: {colors}")
    print("drive done →", OUT)
    if DUPLICATE_SHOTS:
        print(f"FAIL: {len(DUPLICATE_SHOTS)} identical-frame collisions detected:")
        for n, name, digest in DUPLICATE_SHOTS:
            print(f"  {n:02d} {name} ({digest})")
        sys.exit(1)


if __name__ == "__main__":
    main()
