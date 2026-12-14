# DESIGN.md — Oxide-EDA Design-DNA & Craft Specification

## 1. Surface & Accent Tokens (`styles::dna`)
| Token | Hex | Role |
|---|---|---|
| `sunken` | `#353535` | Canvas backdrop, recessed inputs, code/log wells |
| `panel` | `#3B3B3B` | Docked panels, inspector cards, property sheets |
| `chrome` | `#404040` | Top bar, Quick Access strip, status bar, layer strip |
| `elevated` | `#484848` | Popovers, floating `Panels` menu, active tabs |
| `BORDER_CONTROL` | `#545454` | 1px control borders (pair with inner highlight) |
| `text` | `#DCDCDC` | Primary readable text (`8.17:1` on `panel`) |
| `muted` | `>= #ADADAD` | Secondary labels (WCAG AA `>= 4.5:1` on `panel`/`chrome`) |
| `accent` | `#E8912D` | Primary Oxide-EDA CTA, active layer/tool indicator |
| `ACCENT_SELECTION` | `#6283A2` | Selection highlight & focus ring (with `#DCDCDC` text) |
| `STATUS_PASS` | `#739155` | Pass badge fill (pair with high-contrast label) |
| `STATUS_WARN` | `#9B6548` | Warning badge fill (pair with high-contrast label) |

## 2. Hard Craft Gates
- **WCAG AA Contrast**: Every text/surface pair MUST achieve `>= 4.5:1` contrast ratio.
- **No Raw Unicode UI Icons**: Never use raw unicode glyphs (`✓`, `→`, `•`, `✕`, `▶`, `◀`, `⚠`) for UI icons; use crisp SVG assets via `iced::widget::svg`.
- **Spacing Rhythm**: Strict 4px/8px grid (`4`, `8`, `12`, `16`, `24`).
- **Motion (`emil-design-eng`)**: 150–220ms critically-damped springs for popovers, `RoutingHUD`, and toasts; respect `prefers-reduced-motion`.
