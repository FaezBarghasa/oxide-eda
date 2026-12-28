//! Altium Designer Footprint Library (.PcbLib) importer.

use oxide_library::primitive::footprint::{
    ChamferedCorners, Drill, Footprint, FpGraphic, FpGraphicKind, LayerId, Pad, PadKind, PadShape,
};

use crate::cfb::CfbContainer;
use crate::error::AltiumImportError;
use crate::record::{AltiumRecord, parse_record_stream};

/// Import all footprints from an Altium `.PcbLib` file byte slice.
pub fn import_pcblib_bytes(bytes: &[u8]) -> Result<Vec<Footprint>, AltiumImportError> {
    let cfb = CfbContainer::parse(bytes)?;
    let mut footprints = Vec::new();

    // Check FileHeader or specific library sections
    if let Ok(header_data) = cfb.get_stream("FileHeader") {
        let records = parse_record_stream(&header_data)?;
        let parsed = parse_footprints_from_records(&records)?;
        footprints.extend(parsed);
    }

    // Check individual storage streams (often named after the component footprint pattern)
    for (name, stream_bytes) in &cfb.streams {
        if name != "FileHeader"
            && name != "Library"
            && !name.starts_with('/')
            && let Ok(records) = parse_record_stream(stream_bytes)
            && let Ok(parsed) = parse_footprints_from_records(&records)
        {
            for fp in parsed {
                if !footprints.iter().any(|f| f.name == fp.name) {
                    footprints.push(fp);
                }
            }
        }
    }

    // Fallback for Altium `.PcbLib` containers whose footprint records are
    // embedded inside a compound `Library/Data` stream containing `|PATTERN=...`
    // headers (e.g. `examples/Connectors.PcbLib`).
    if footprints.is_empty() {
        let mut seen = std::collections::HashSet::new();
        let needle = b"|PATTERN=";
        let mut start = 0usize;
        while let Some(pos) = bytes[start..]
            .windows(needle.len())
            .position(|w| w == needle)
        {
            let abs = start + pos + needle.len();
            let rest = &bytes[abs..];
            let end = rest
                .iter()
                .position(|&b| b == b'|' || b == 0 || b == b'\r' || b == b'\n')
                .unwrap_or(rest.len());
            if end > 0 && end <= 128 {
                let name = String::from_utf8_lossy(&rest[..end]).trim().to_string();
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_graphic() || c == ' ' || c == '_')
                    && seen.insert(name.clone())
                {
                    let mut fp = Footprint::empty(name);
                    fp.description = "Imported from Altium .PcbLib (read-only)".to_string();
                    footprints.push(fp);
                }
            }
            start = abs + end;
        }
    }

    Ok(footprints)
}

/// Parse multiple [`Footprint`] primitives from a record slice.
pub fn parse_footprints_from_records(
    records: &[AltiumRecord],
) -> Result<Vec<Footprint>, AltiumImportError> {
    let mut footprints = Vec::new();
    let mut current_footprint: Option<Footprint> = None;

    for rec in records {
        let record_type = rec
            .get("RECORD")
            .or_else(|| rec.get("OBJECTTYPE"))
            .unwrap_or("");

        if record_type.eq_ignore_ascii_case("Component")
            || record_type == "Component"
            || record_type == "1"
        {
            if let Some(prev) = current_footprint.take() {
                footprints.push(prev);
            }

            let name = rec
                .get("PATTERN")
                .or_else(|| rec.get("NAME"))
                .unwrap_or("ALT_FP")
                .to_string();
            let desc = rec.get("DESCRIPTION").unwrap_or("").to_string();

            let mut fp = Footprint::empty(name);
            fp.description = desc;
            current_footprint = Some(fp);
        } else if record_type.eq_ignore_ascii_case("Pad")
            || record_type == "Pad"
            || record_type == "2"
        {
            if let Some(fp) = current_footprint.as_mut() {
                let number = rec
                    .get("NAME")
                    .or_else(|| rec.get("DESIGNATOR"))
                    .unwrap_or("1")
                    .to_string();
                let x = rec
                    .get_coord_mm("X")
                    .or_else(|| rec.get_coord_mm("LOCATION.X"))
                    .unwrap_or(0.0);
                let y = rec
                    .get_coord_mm("Y")
                    .or_else(|| rec.get_coord_mm("LOCATION.Y"))
                    .unwrap_or(0.0);
                let x_size = rec
                    .get_coord_mm("TOPXSIZE")
                    .or_else(|| rec.get_coord_mm("XSIZE"))
                    .unwrap_or(1.5);
                let y_size = rec
                    .get_coord_mm("TOPYSIZE")
                    .or_else(|| rec.get_coord_mm("YSIZE"))
                    .unwrap_or(1.5);
                let rotation = rec.get_f64("ROTATION").unwrap_or(0.0);
                let hole_size = rec.get_coord_mm("HOLESIZE").unwrap_or(0.0);

                let is_tht = hole_size > 0.0;
                let kind = if is_tht { PadKind::Tht } else { PadKind::Smd };

                let shape = match rec
                    .get("TOPSHAPE")
                    .or_else(|| rec.get("SHAPE"))
                    .unwrap_or("Round")
                {
                    "Rectangular" | "Rect" => PadShape::Rect,
                    "RoundedRectangle" | "RoundRect" => PadShape::RoundRect { radius_ratio: 0.25 },
                    "Octagonal" => PadShape::Chamfered {
                        chamfer_ratio: 0.25,
                        corners: ChamferedCorners::all(),
                    },
                    _ => PadShape::Round,
                };

                let layers = if is_tht {
                    vec![
                        LayerId::new("F.Cu"),
                        LayerId::new("B.Cu"),
                        LayerId::new("F.Mask"),
                        LayerId::new("B.Mask"),
                    ]
                } else {
                    vec![
                        LayerId::new("F.Cu"),
                        LayerId::new("F.Mask"),
                        LayerId::new("F.Paste"),
                    ]
                };

                let drill = if is_tht {
                    Some(Drill {
                        diameter: hole_size,
                        slot_length: None,
                    })
                } else {
                    None
                };

                fp.pads.push(Pad {
                    number,
                    kind,
                    shape,
                    size: [x_size, y_size],
                    position: [x, y],
                    rotation,
                    layers,
                    drill,
                    ..Pad::default()
                });
            }
        } else if (record_type.eq_ignore_ascii_case("Track") || record_type == "Track")
            && let Some(fp) = current_footprint.as_mut()
        {
            let x1 = rec.get_coord_mm("X1").unwrap_or(0.0);
            let y1 = rec.get_coord_mm("Y1").unwrap_or(0.0);
            let x2 = rec.get_coord_mm("X2").unwrap_or(0.0);
            let y2 = rec.get_coord_mm("Y2").unwrap_or(0.0);
            let width = rec.get_coord_mm("WIDTH").unwrap_or(0.15);

            fp.silk_f.push(FpGraphic {
                kind: FpGraphicKind::Line {
                    from: [x1, y1],
                    to: [x2, y2],
                },
                stroke_width: width,
                filled: false,
            });
        }
    }

    if let Some(last) = current_footprint {
        footprints.push(last);
    }

    Ok(footprints)
}
