#!/usr/bin/env python3
"""Tail of the full session: recent-file reopen test + composites + summary."""
import os
import subprocess
import time
from pathlib import Path
from PIL import Image

ROOT = "/home/jrad/RustroverProjects/oxide-eda"
OUT = f"{ROOT}/.context/real-user-shots"
COMP = f"{ROOT}/.context/parity-composites"
BIN = f"{ROOT}/target/debug/oxide"
ENV = {k: v for k, v in os.environ.items() if k != "WAYLAND_DISPLAY"}
ENV["DISPLAY"] = ":99"
ENV.pop("XDG_SESSION_TYPE", None)


def run(cmd, **kw):
    return subprocess.run(cmd, shell=isinstance(cmd, str), env=ENV,
                          capture_output=True, text=True, **kw)


def grab(out):
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
         "-video_size", "1920x1400", "-framerate", "30",
         "-i", ":99", "-frames:v", "1", out], check=True, env=ENV)


def probe(path):
    im = Image.open(path).convert("RGB")
    colors = set()
    for y in range(0, min(900, im.height), 20):
        for x in range(0, min(1400, im.width), 20):
            colors.add(im.getpixel((x, y)))
    return len(colors)


def main():
    os.makedirs(COMP, exist_ok=True)
    # ── recent-file one-click reopen ──
    proc = subprocess.Popen([BIN], env=ENV, stdout=subprocess.DEVNULL,
                            stderr=subprocess.PIPE, stdin=subprocess.DEVNULL)
    time.sleep(10.0)
    r = run('xdotool search --name "Oxide"')
    wid = r.stdout.strip().splitlines()[-1] if r.stdout.strip() else None
    if wid:
        run(f"xdotool windowfocus {wid}")
        g = run(f"xdotool getwindowgeometry --shell {wid}").stdout
        kv = dict(line.split("=", 1) for line in g.strip().splitlines() if "=" in line)
        wx, wy = int(kv.get("X", 0)), int(kv.get("Y", 0))
        before = f"{OUT}/_before_recent.png"
        grab(before)
        run(f"xdotool mousemove {wx+120} {wy+170} click --window {wid} 1")
        time.sleep(1.5)
        after = f"{OUT}/60-recent-file-reopen.png"
        grab(after)
        ia = Image.open(before).convert("RGB")
        ib = Image.open(after).convert("RGB")
        changed = sum(
            1 for y in range(0, 900, 16) for x in range(0, 1400, 16)
            if sum(abs(ia.getpixel((x, y))[c] - ib.getpixel((x, y))[c])
                   for c in range(3)) / 3 > 24)
        print(f"recent-reopen: block-diff cells changed = {changed} "
              f"({'document opened' if changed > 50 else 'NO VISIBLE CHANGE — click missed the row'})")
        print(f"  60-recent-file-reopen.png uniq colours: {probe(after)}")
    else:
        print("recent-reopen: NO WINDOW")
    proc.kill()

    # ── composites ──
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
    GW, GH, THRESH = 32, 20, 24

    def grid_distance(a, b):
        ia = a.resize((GW * 16, GH * 16))
        ib = b.resize((GW * 16, GH * 16))
        pa, pb = ia.load(), ib.load()
        total = over = 0
        for y in range(GH):
            for x in range(GW):
                d = sum(abs(pa[x * 16, y * 16][c] - pb[x * 16, y * 16][c])
                        for c in range(3)) / 3
                total += d
                if d > THRESH:
                    over += 1
        return total / (GW * GH) / 255 * 100, over

    print("== Composites ==")
    lines = ["| State | Grid dist | Cells>24 | Verdict | Old (16:13 audit) |",
             "|---|---|---|---|---|"]
    OLD = {"design-space": 44.7, "main-menus": 56.5, "projects-panel": 9.2,
           "pcb-editor": 20.7, "3d-view": 26.0, "find-similar-dialog": 5.7,
           "routing-active-bar": 30.2, "sch-editor": 76.9,
           "f1-overlay": 8.8, "properties-panel": 58.0,
           "messages-panel": 8.1, "preferences": 16.1}
    for shot_name, ref_name, label in PAIRS:
        sp = Path(OUT) / shot_name
        _m = list(PICS.rglob(ref_name))
        rp = _m[0] if _m else PICS / ref_name
        if not sp.exists() or not rp.exists():
            lines.append(f"| {label} | — | — | missing | |")
            continue
        oxide = Image.open(sp).convert("RGB").crop((0, 0, 1400, 900))
        ad = Image.open(rp).convert("RGB")
        dist, over = grid_distance(oxide, ad)
        h = max(oxide.height, ad.height)
        comp = Image.new("RGB", (oxide.width + ad.width + 8, h), (20, 20, 20))
        comp.paste(oxide, (0, 0))
        comp.paste(ad, (oxide.width + 8, 0))
        comp.save(f"{COMP}/{label}_vs_AD.png")
        verdict = "close" if dist < 35 else ("content" if dist < 60 else "open")
        old = OLD.get(label)
        delta = f"{dist - old:+.1f}" if old is not None else "—"
        lines.append(f"| {label} | **{dist:.1f}** | {over} | {verdict} | {old} ({delta}) |")
        print(f"  {label}: dist {dist:.1f} cells>24 {over} (old {old}, delta {delta})")
    (Path(COMP) / "COMPARISON.md").write_text(
        "# Matched-state composites — Oxide vs Altium Designer\n"
        "# Re-run 2026-12-22 evening, fresh v1.5.0 build, 60-shot real-user drive.\n\n"
        "Left = Oxide (window cropped from screen grab), right = AD reference.\n"
        "Grid distance: mean abs diff over a 32x20-block common grid, 0-100 scale.\n\n"
        + "\n".join(lines) + "\n")

    # ── shot summary ──
    shots = sorted(Path(OUT).glob("[0-9][0-9]-*.png"))
    print(f"\n== {len(shots)} shots in {OUT} ==")
    for s in shots:
        print(f"  {s.name}: {probe(str(s))} uniq colours")


if __name__ == "__main__":
    main()
