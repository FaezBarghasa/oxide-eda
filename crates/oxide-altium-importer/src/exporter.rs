//! P14/B11 — Altium `.PcbDoc` write-back (bidirectional counterpart of
//! [`crate::pcb_importer`]).
//!
//! Writes a minimal OLE2/CFB container (512-byte sectors, no MiniFAT —
//! every stream uses a regular FAT chain) holding `Components`, `Pads`,
//! and `Vias` streams of length-prefixed pipe-delimited records — the
//! exact shapes the importer reads.
//!
//! # Honest floor
//!
//! * Tracks/zones/stackup are **not** exported (text-record subset only).
//! * On re-import, pads attach to the *last* footprint (the importer's
//!   documented behaviour) — multi-footprint pad fidelity needs the
//!   binary `Pads6` format, out of scope here.
//! * Coordinates round-trip through integer mil (0.0254 mm), matching
//!   Altium's internal units.

use oxide_types::pcb::PcbBoard;

use crate::error::AltiumImportError;

const SECTOR_SIZE: usize = 512;
const ENDOFCHAIN: u32 = 0xFFFFFFFE;
const FATSECT: u32 = 0xFFFFFFFD;
const FREESECT: u32 = 0xFFFFFFFF;
const CFB_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// mm → Altium internal units (mil).
fn mil(mm: f64) -> i64 {
    (mm / 0.0254).round() as i64
}

/// Serialize pipe-delimited records as a length-prefixed stream.
fn record_stream(records: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for r in records {
        out.extend_from_slice(&(r.len() as u32).to_le_bytes());
        out.extend_from_slice(r.as_bytes());
    }
    out
}

fn esc(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ")
}

/// Export a [`PcbBoard`] to `.PcbDoc` bytes (CFB container).
pub fn export_pcbdoc_bytes(board: &PcbBoard) -> Result<Vec<u8>, AltiumImportError> {
    let mut comp_records = Vec::new();
    let mut pad_records = Vec::new();
    for fp in &board.footprints {
        comp_records.push(format!(
            "|RECORD=Component|SOURCEDESIGNATOR={}|PATTERN={}|COMMENT={}|LOCATION.X={}|LOCATION.Y={}|ROTATION={}|LAYER={}",
            esc(&fp.reference),
            esc(&fp.footprint_id),
            esc(&fp.value),
            mil(fp.position.x),
            mil(fp.position.y),
            fp.rotation,
            esc(if fp.layer.is_empty() { "Top Layer" } else { &fp.layer }),
        ));
        for pad in &fp.pads {
            let shape = match pad.shape {
                oxide_types::pcb::PadShape::Circle => "Round",
                oxide_types::pcb::PadShape::Rect => "Rectangular",
                oxide_types::pcb::PadShape::Oval => "Oval",
                oxide_types::pcb::PadShape::RoundRect => "RoundedRectangle",
                _ => "Rectangular",
            };
            let layer = if pad.layers.is_empty() {
                "Multi-Layer".to_string()
            } else {
                pad.layers[0].clone()
            };
            pad_records.push(format!(
                "|RECORD=Pad|NAME={}|LOCATION.X={}|LOCATION.Y={}|TOPXSIZE={}|TOPYSIZE={}|HOLESIZE={}|TOPSHAPE={}|LAYER={}",
                esc(&pad.number),
                mil(pad.position.x),
                mil(pad.position.y),
                mil(pad.size.x),
                mil(pad.size.y),
                mil(pad.drill.as_ref().map(|d| d.diameter).unwrap_or(0.0)),
                shape,
                esc(&layer),
            ));
        }
    }
    let via_records: Vec<String> = board
        .vias
        .iter()
        .map(|v| {
            format!(
                "|RECORD=Via|LOCATION.X={}|LOCATION.Y={}|DIAMETER={}|HOLESIZE={}|NET={}",
                mil(v.position.x),
                mil(v.position.y),
                mil(v.diameter),
                mil(v.drill),
                v.net
            )
        })
        .collect();

    let streams: Vec<(&str, Vec<u8>)> = vec![
        ("Components", record_stream(&comp_records)),
        ("Pads", record_stream(&pad_records)),
        ("Vias", record_stream(&via_records)),
    ];
    write_cfb(&streams)
}

/// Write named streams into a minimal CFB container.
fn write_cfb(streams: &[(&str, Vec<u8>)]) -> Result<Vec<u8>, AltiumImportError> {
    let n_streams = streams.len();
    let dir_sectors = ((n_streams + 1) * 128).div_ceil(SECTOR_SIZE) as u32;
    // Sector layout: 0=FAT, 1..1+dir=directory, then stream data.
    let dir_start = 1u32;
    let mut next_sector = dir_start + dir_sectors;
    let mut stream_start: Vec<u32> = Vec::new();
    let mut stream_sectors: Vec<u32> = Vec::new();
    for (_, data) in streams {
        let secs = (data.len().div_ceil(SECTOR_SIZE)).max(1) as u32;
        stream_start.push(next_sector);
        stream_sectors.push(secs);
        next_sector += secs;
    }
    let total_sectors = next_sector as usize;

    // FAT
    let mut fat = vec![FREESECT; SECTOR_SIZE / 4];
    fat[0] = FATSECT;
    for i in 0..dir_sectors {
        fat[(dir_start + i) as usize] = if i + 1 < dir_sectors {
            dir_start + i + 1
        } else {
            ENDOFCHAIN
        };
    }
    for (idx, &secs) in stream_sectors.iter().enumerate() {
        let start = stream_start[idx];
        for i in 0..secs {
            fat[(start + i) as usize] = if i + 1 < secs {
                start + i + 1
            } else {
                ENDOFCHAIN
            };
        }
    }
    let fat_bytes: Vec<u8> = fat.iter().flat_map(|v| v.to_le_bytes()).collect();

    // Directory entries: 0=root, 1..=streams linked via right_sibling.
    let mut dir = vec![0u8; dir_sectors as usize * SECTOR_SIZE];
    write_dir_entry(
        &mut dir,
        0,
        &DirEntrySpec {
            name: "Root Entry",
            obj_type: 5,
            left: ENDOFCHAIN,
            right: ENDOFCHAIN,
            child: 1,
            start_sec: ENDOFCHAIN,
            size: 0,
        },
    );
    for (i, (name, data)) in streams.iter().enumerate() {
        let idx = i + 1;
        let right = if idx < n_streams {
            (idx + 1) as u32
        } else {
            ENDOFCHAIN
        };
        write_dir_entry(
            &mut dir,
            idx,
            &DirEntrySpec {
                name,
                obj_type: 2,
                left: ENDOFCHAIN,
                right,
                child: ENDOFCHAIN,
                start_sec: stream_start[i],
                size: data.len() as u64,
            },
        );
    }

    // Header (512 bytes = sector -1).
    let mut out = vec![0u8; SECTOR_SIZE];
    out[0..8].copy_from_slice(&CFB_MAGIC);
    out[24..26].copy_from_slice(&0x003Eu16.to_le_bytes()); // minor version
    out[26..28].copy_from_slice(&0x0003u16.to_le_bytes()); // major version 3
    out[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes()); // byte order
    out[30..32].copy_from_slice(&9u16.to_le_bytes()); // sector shift 512
    out[32..34].copy_from_slice(&6u16.to_le_bytes()); // mini sector shift 64
    out[44..48].copy_from_slice(&1u32.to_le_bytes()); // num FAT sectors
    out[48..52].copy_from_slice(&dir_start.to_le_bytes()); // first dir sector
    out[56..60].copy_from_slice(&4096u32.to_le_bytes()); // mini cutoff
    out[60..64].copy_from_slice(&ENDOFCHAIN.to_le_bytes()); // first MiniFAT (none)
    out[64..68].copy_from_slice(&0u32.to_le_bytes()); // num MiniFAT
    out[68..72].copy_from_slice(&ENDOFCHAIN.to_le_bytes()); // first DIFAT
    out[72..76].copy_from_slice(&0u32.to_le_bytes()); // num DIFAT
    out[76..80].copy_from_slice(&0u32.to_le_bytes()); // DIFAT[0] = FAT sector 0
    for i in 1..109 {
        let off = 76 + i * 4;
        out[off..off + 4].copy_from_slice(&FREESECT.to_le_bytes());
    }
    assert_eq!(
        total_sectors * SECTOR_SIZE + SECTOR_SIZE,
        out.len() + total_sectors * SECTOR_SIZE
    );

    out.extend_from_slice(&fat_bytes);
    out.extend_from_slice(&dir);
    for (_, data) in streams {
        let mut padded = data.clone();
        padded.resize(padded.len().div_ceil(SECTOR_SIZE).max(1) * SECTOR_SIZE, 0);
        out.extend_from_slice(&padded);
    }
    Ok(out)
}

struct DirEntrySpec<'a> {
    name: &'a str,
    obj_type: u8,
    left: u32,
    right: u32,
    child: u32,
    start_sec: u32,
    size: u64,
}

fn write_dir_entry(dir: &mut [u8], idx: usize, spec: &DirEntrySpec) {
    let DirEntrySpec {
        name,
        obj_type,
        left,
        right,
        child,
        start_sec,
        size,
    } = spec;
    let (left, right, child, start_sec, size, obj_type) =
        (*left, *right, *child, *start_sec, *size, *obj_type);
    let base = idx * 128;
    for (i, u) in name.encode_utf16().enumerate() {
        dir[base + i * 2..base + i * 2 + 2].copy_from_slice(&u.to_le_bytes());
    }
    // Include the terminating null in the name length (UTF-16 code units ×2).
    let name_len = ((name.encode_utf16().count() + 1) * 2) as u16;
    dir[base + 64..base + 66].copy_from_slice(&name_len.to_le_bytes());
    dir[base + 66] = obj_type;
    dir[base + 67] = 1;
    dir[base + 68..base + 72].copy_from_slice(&left.to_le_bytes());
    dir[base + 72..base + 76].copy_from_slice(&right.to_le_bytes());
    dir[base + 76..base + 80].copy_from_slice(&child.to_le_bytes());
    dir[base + 116..base + 120].copy_from_slice(&start_sec.to_le_bytes());
    dir[base + 120..base + 128].copy_from_slice(&size.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{Footprint, Pad, PadShape, PadType, Point as PcbPoint, Via};

    #[test]
    fn pcbdoc_round_trip_components_and_last_footprint_pads() {
        let mut board = PcbBoard::default();
        board.footprints.push(Footprint {
            uuid: uuid::Uuid::new_v4(),
            reference: "R1".into(),
            value: "10k".into(),
            footprint_id: "0603".into(),
            position: PcbPoint::new(10.0, 20.0),
            rotation: 90.0,
            layer: "Top Layer".into(),
            locked: false,
            pads: vec![Pad {
                uuid: uuid::Uuid::new_v4(),
                number: "1".into(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: PcbPoint::new(9.2, 20.0),
                size: PcbPoint::new(0.8, 0.9),
                drill: None,
                layers: vec!["Top Layer".into()],
                net: None,
                roundrect_ratio: 0.0,
            }],
            graphics: Vec::new(),
            properties: Vec::new(),
            bodies: Vec::new(),
        });
        board.vias.push(Via {
            uuid: uuid::Uuid::new_v4(),
            position: PcbPoint::new(5.0, 5.0),
            diameter: 0.6,
            drill: 0.3,
            layers: vec!["Top Layer".into(), "Bottom Layer".into()],
            net: 1,
            via_type: oxide_types::pcb::ViaType::Through,
            via_span: None,
        });

        let bytes = export_pcbdoc_bytes(&board).expect("export");
        // CFB magic present.
        assert_eq!(&bytes[0..8], &CFB_MAGIC);

        let back = crate::pcb_importer::import_pcbdoc_bytes(&bytes).expect("reimport");
        assert_eq!(
            back.footprints.len(),
            1,
            "components survive: {:?}",
            back.footprints
                .iter()
                .map(|f| &f.reference)
                .collect::<Vec<_>>()
        );
        let fp = &back.footprints[0];
        assert_eq!(fp.reference, "R1");
        assert_eq!(fp.footprint_id, "0603");
        assert!((fp.position.x - 10.0).abs() < 0.03, "x={}", fp.position.x);
        assert!((fp.position.y - 20.0).abs() < 0.03, "y={}", fp.position.y);
        // Pads attach to last (only) footprint — the round-trip slice.
        assert_eq!(fp.pads.len(), 1);
        assert_eq!(back.vias.len(), 1);
    }
}
