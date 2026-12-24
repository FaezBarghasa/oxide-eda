# Clean-Room IP & Asset Policy

**Scope:** `oxide-eda` repository and release artifacts.

## 1. Quarantined External Reference Material
- External vendor documentation archives (`reference-docs.zip`, `altium_ui_catalog.json`, `reference/`, `refernces/`) must **never** be committed to Git or bundled into release artifacts.
- Behavioral requirements derived from external references must be restated in original engineering prose before implementation.

## 2. Prohibited Artifacts in Public Tree & Binaries
- Verbatim vendor `.rcs` resource dumps or menu caption tables.
- Vendor `.chm` help files or `DXP://` help URIs.
- Vendor raster icons (`.bmp`/`.png`) or trademarked product logos.
- Unattributed third-party assets outside `LICENSE` / `NOTICE` terms.

## 3. Permitted Compatibility Surface
- Original, clean-room command names and UI captions in Oxide's `CommandRegistry`.
- Functional keyboard shortcuts and mouse gestures (e.g., `P,T`, `Shift+R`, `Tab`, `L`, `Ctrl+D`, `Ctrl+K`).
- Optional search aliases in the `Ctrl+K` command palette solely to help migrating engineers discover Oxide's equivalent tool.

## 4. Automated Verification
Run prior to release / PR merge:
```bash
git grep -n -E 'DXP://|\.chm\b' -- crates/ || echo "OK: no DXP:// or .chm refs in crates/"
git ls-files | grep -E '(reference-docs\.zip|altium_ui_catalog\.json|^refernces/|^reference/|assets/icons/alplab/)' || echo "OK: no quarantined archives or duplicate brand icon trees tracked"
```
