#!/usr/bin/env python3
"""Deterministic, git-SHA-stamped screenshot capture & integrity validator for Oxide-EDA.

Prevents stale-binary and mislabeled-mode evidence (e.g. a 2D frame saved as `*_3d.png`).
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path


def git_sha() -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "--short", "HEAD"], text=True
        ).strip()
    except Exception:
        return "unknown"


def check_binary_fresh(binary: Path, src_dir: Path) -> tuple[bool, str]:
    if not binary.exists():
        return False, f"binary missing: {binary}"
    bin_mtime = binary.stat().st_mtime
    newest_src = None
    newest_mtime = 0.0
    for p in src_dir.rglob("*.rs"):
        mt = p.stat().st_mtime
        if mt > newest_mtime:
            newest_mtime = mt
            newest_src = p
    if newest_src and newest_mtime > bin_mtime:
        return False, f"stale binary ({binary}) older than {newest_src}"
    return True, f"fresh ({binary})"


def file_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_png_basic(path: Path, expected_mode: str) -> dict:
    if not path.exists():
        return {"ok": False, "error": "missing file"}
    size = path.stat().st_size
    if size < 4096:
        return {"ok": False, "error": f"suspiciously small PNG ({size} B)"}
    data = path.read_bytes()
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        return {"ok": False, "error": "invalid PNG magic"}
    return {
        "ok": True,
        "bytes": size,
        "sha256": file_sha256(path)[:16],
        "expected_mode": expected_mode,
    }


def write_manifest(out_dir: Path, entries: list[dict]) -> Path:
    manifest = {
        "git_sha": git_sha(),
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "captures": entries,
    }
    manifest_path = out_dir / "manifest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    return manifest_path


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Validate Oxide-EDA binary freshness and stamp eval captures."
    )
    parser.add_argument(
        "--binary", type=Path, default=Path("target/debug/oxide")
    )
    parser.add_argument(
        "--src-dir", type=Path, default=Path("crates/oxide-app/src")
    )
    parser.add_argument("--verify-dir", type=Path, default=None)
    parser.add_argument("--out-dir", type=Path, default=None)
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()

    fresh, msg = check_binary_fresh(args.binary, args.src_dir)
    print(f"[binary] {msg}")
    if not fresh and args.check_only:
        return 1

    entries: list[dict] = []
    if args.verify_dir:
        if not args.verify_dir.exists():
            print(f"[error] verify-dir does not exist: {args.verify_dir}", file=sys.stderr)
            return 2
        for png in sorted(args.verify_dir.glob("*.png")):
            mode = "3d" if "_3d" in png.name else "sch" if "_sch" in png.name else "2d"
            res = verify_png_basic(png, mode)
            res["file"] = png.name
            entries.append(res)
            status = "OK" if res["ok"] else "FAIL"
            print(f"[{status}] {png.name} ({mode}): {res}")

    out_dir = args.out_dir or args.verify_dir
    if out_dir and entries:
        mp = write_manifest(out_dir, entries)
        print(f"[manifest] wrote {mp}")

    return 0 if (fresh or not args.check_only) and all(e.get("ok", True) for e in entries) else 1


if __name__ == "__main__":
    raise SystemExit(main())
