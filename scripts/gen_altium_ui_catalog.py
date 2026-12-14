#!/usr/bin/env python3
"""Regenerate altium_ui_catalog.json from the AD26 `.rcs` UI resource files.

Altium defines its entire UI (menus, toolbars, shortcuts) in text-based `.rcs`
files. Each record spans one or more lines and carries fields:
`Command` (namespace:action), `Caption`, `Image`, `Shortcut1/2`, `Params`,
`Description`, terminated by the `End` keyword; `//` starts a line comment.
Records may be prefixed by an object line such as `PL PLPcb:Undo`.

Usage:
    python3 scripts/gen_altium_ui_catalog.py [AD26 System dir] [out json]

Defaults: reference/AD26/System -> refernces/AltiumDesigner/decompiled/altium_ui_catalog.json
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

# Key='value' pairs; values may contain escaped quotes. Keys may have spaces
# around `=` in some Altium files (e.g. `Shortcut1 = 'Minus'`).
FIELD_RE = re.compile(r"(\w+)\s*=\s*'((?:[^'\\]|\\.)*)'")


def strip_comment(line: str) -> str:
    """Remove a trailing `//` comment that sits outside single quotes."""
    in_quote = False
    for i, ch in enumerate(line):
        if ch == "'":
            in_quote = not in_quote
        elif ch == "/" and not in_quote and line[i + 1 : i + 2] == "/":
            return line[:i]
    return line


def parse_rcs(path: Path) -> list[dict]:
    """Parse one `.rcs` file into a list of command dicts."""
    commands: list[dict] = []
    buf = ""
    object_line = ""

    def flush() -> None:
        nonlocal buf, object_line
        fields = dict(FIELD_RE.findall(buf))
        command = fields.get("Command", "")
        if command:
            commands.append(
                {
                    "command": command,
                    "caption": fields.get("Caption", ""),
                    "image": fields.get("Image", ""),
                    "shortcut1": fields.get("Shortcut1", ""),
                    "shortcut2": fields.get("Shortcut2", ""),
                    "params": fields.get("Params", ""),
                    "description": fields.get("Description", ""),
                    "object": object_line,
                }
            )
        buf = ""
        object_line = ""

    for raw in path.read_text(encoding="utf-8-sig", errors="replace").splitlines():
        line = strip_comment(raw).strip()
        if not line:
            continue
        if not buf:
            # A fresh record may start with an object prefix (tokens such as
            # `PL PLPcb:Undo`) before the first `Key=` field.
            m = re.match(r"^((?:[\w.:-]+[ \t]+)+?)(?=[A-Za-z][\w-]*\s*=)", line)
            if m and m.group(1).strip():
                object_line = " ".join(m.group(1).split())
                line = line[m.end() :]
        buf = f"{buf} {line}".strip() if buf else line
        if re.search(r"(?:^|\s)End\s*$", buf, re.IGNORECASE):
            flush()

    if buf.strip():  # unterminated tail record
        flush()
    return commands


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    system_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "reference/AD26/System"
    out_path = (
        Path(sys.argv[2])
        if len(sys.argv) > 2
        else root / "refernces/AltiumDesigner/decompiled/altium_ui_catalog.json"
    )

    catalog: dict[str, list[dict]] = {}
    for rcs in sorted(system_dir.glob("*.rcs")):
        cmds = parse_rcs(rcs)
        if cmds:
            catalog[rcs.name] = cmds

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(catalog, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    total = sum(len(v) for v in catalog.values())
    unique = len({c["command"] for cmds in catalog.values() for c in cmds})
    print(f"{len(catalog)} .rcs files, {total} command entries, {unique} unique commands")
    print(f"wrote {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())