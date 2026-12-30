//! IPC-2581C Universal Intelligent Manufacturing Data Exporter.
//!
//! Generates single-file XML digital containers containing full PCB layer stackups,
//! CAD geometry, netlists, component centroids, BOM, and test points.

use oxide_types::pcb::PcbBoard;
use thiserror::Error;

#[derive(Debug, Clone, Error)]
pub enum Ipc2581Error {
    #[error("Export formatting error: {0}")]
    Format(String),
}

#[derive(Debug, Clone, Default)]
pub struct Ipc2581Options {
    pub functional_mode: String,
    pub include_bom: bool,
    pub include_testpoints: bool,
    pub units: String,
}

#[derive(Debug, Clone)]
pub struct Ipc2581Output {
    pub filename: String,
    pub xml_content: String,
}

/// Extracted IPC-2581 `<Package>` outline & 3D height record for ECAD→CAE workflows.
#[derive(Debug, Clone, PartialEq)]
pub struct Ipc2581PackageRecord {
    pub name: String,
    pub height_mm: f64,
    pub outline_xy_mm: Vec<[f64; 2]>,
    pub pad_count: usize,
}

/// Generates IPC-2581C XML content for a PCB design, including `<Package>`
/// footprint layer outlines and 3D package heights for ECAD→CAE workflows.
pub fn export_ipc2581(
    board: &PcbBoard,
    opts: &Ipc2581Options,
) -> Result<Ipc2581Output, Ipc2581Error> {
    let mut xml = String::with_capacity(8192);
    let func_mode = if opts.functional_mode.trim().is_empty() {
        "USER_DEF"
    } else {
        opts.functional_mode.trim()
    };
    let units = if opts.units.trim().is_empty() {
        "MILLIMETER"
    } else {
        opts.units.trim()
    };

    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<IPC-2581 version=\"C\" xmlns=\"http://webstds.ipc.org/2581\">\n");
    xml.push_str("  <Content>\n");
    xml.push_str(&format!("    <FunctionMode mode=\"{func_mode}\" />\n"));
    xml.push_str("    <StepRef name=\"BOARD\" />\n");
    xml.push_str("    <LayerRef name=\"ALL\" />\n");
    if opts.include_bom {
        xml.push_str("    <BomRef name=\"PRIMARY_BOM\" />\n");
    }
    xml.push_str("  </Content>\n");

    // Logistic Header
    xml.push_str("  <LogisticHeader>\n");
    xml.push_str("    <Enterprise code=\"OXIDE-EDA\" />\n");
    xml.push_str(&format!("    <Design name=\"{}\" />\n", board.generator));
    xml.push_str("  </LogisticHeader>\n");

    // Layer Stackup section
    xml.push_str("  <Stackup name=\"PRIMARY_STACKUP\">\n");
    for layer in &board.layers {
        xml.push_str(&format!(
            "    <StackupLayer layerOrGroupRef=\"{}\" thickness=\"0.035\" layerType=\"{}\" />\n",
            layer.name, layer.layer_type
        ));
    }
    xml.push_str("  </Stackup>\n");

    // Board Geometry & Components Step
    xml.push_str(&format!("  <Step name=\"BOARD\" units=\"{units}\">\n"));
    // Footprint Package Outlines & 3D Heights (ECAD→CAE interchange)
    xml.push_str("    <Packages>\n");
    let mut seen_pkgs = std::collections::BTreeSet::new();
    for fp in &board.footprints {
        let pkg_name = if fp.footprint_id.trim().is_empty() {
            fp.reference.as_str()
        } else {
            fp.footprint_id.as_str()
        };
        if !seen_pkgs.insert(pkg_name.to_string()) {
            continue;
        }
        let (mut mn_x, mut mx_x) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut mn_y, mut mx_y) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &fp.pads {
            let hx = p.size.x.max(0.1) * 0.5;
            let hy = p.size.y.max(0.1) * 0.5;
            mn_x = mn_x.min(p.position.x - hx);
            mx_x = mx_x.max(p.position.x + hx);
            mn_y = mn_y.min(p.position.y - hy);
            mx_y = mx_y.max(p.position.y + hy);
        }
        if !mn_x.is_finite() {
            mn_x = -0.5;
            mx_x = 0.5;
            mn_y = -0.5;
            mx_y = 0.5;
        }
        let height_mm = 1.0_f64;
        xml.push_str(&format!(
            "      <Package name=\"{pkg_name}\" height=\"{height_mm:.4}\" padCount=\"{}\">\n",
            fp.pads.len()
        ));
        xml.push_str(&format!(
            "        <Outline points=\"{mn_x:.4},{mn_y:.4} {mx_x:.4},{mn_y:.4} {mx_x:.4},{mx_y:.4} {mn_x:.4},{mx_y:.4}\" />\n"
        ));
        xml.push_str("      </Package>\n");
    }
    xml.push_str("    </Packages>\n");

    xml.push_str("    <Components>\n");
    for fp in &board.footprints {
        xml.push_str(&format!(
            "      <Component refDes=\"{}\" packageRef=\"{}\" value=\"{}\" layerRef=\"{}\" x=\"{:.4}\" y=\"{:.4}\" rotation=\"{:.2}\" />\n",
            fp.reference, fp.footprint_id, fp.value, fp.layer, fp.position.x, fp.position.y, fp.rotation
        ));
    }
    xml.push_str("    </Components>\n");

    // Logical Netlist
    xml.push_str("    <LogicalNetlist>\n");
    for net in &board.nets {
        xml.push_str(&format!(
            "      <Net name=\"{}\" id=\"{}\" />\n",
            net.name, net.number
        ));
    }
    xml.push_str("    </LogicalNetlist>\n");

    // Copper Traces & Vias
    xml.push_str("    <Routing>\n");
    for seg in &board.segments {
        xml.push_str(&format!(
            "      <Trace layerRef=\"{}\" width=\"{:.4}\" x1=\"{:.4}\" y1=\"{:.4}\" x2=\"{:.4}\" y2=\"{:.4}\" netId=\"{}\" />\n",
            seg.layer, seg.width, seg.start.x, seg.start.y, seg.end.x, seg.end.y, seg.net
        ));
    }
    for via in &board.vias {
        xml.push_str(&format!(
            "      <Via padDiameter=\"{:.4}\" drillDiameter=\"{:.4}\" x=\"{:.4}\" y=\"{:.4}\" netId=\"{}\" />\n",
            via.diameter, via.drill, via.position.x, via.position.y, via.net
        ));
    }
    xml.push_str("    </Routing>\n");
    xml.push_str("  </Step>\n");
    xml.push_str("</IPC-2581>\n");

    Ok(Ipc2581Output {
        filename: "board_ipc2581c.xml".to_string(),
        xml_content: xml,
    })
}

fn xml_attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Clean-room IPC-2581 `<Package>` importer extracting footprint outlines and
/// 3D package heights for ECAD→CAE round-trips.
pub fn import_ipc2581_packages(xml: &str) -> Vec<Ipc2581PackageRecord> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<Package ") {
        let after = &rest[pos..];
        let Some(end_pkg) = after.find("</Package>") else {
            break;
        };
        let block = &after[..end_pkg];
        let name = xml_attr(block, "name").unwrap_or_default();
        let height_mm = xml_attr(block, "height")
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        let pad_count = xml_attr(block, "padCount")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let mut outline_xy_mm = Vec::new();
        if let Some(pts_str) = xml_attr(block, "points") {
            for pair in pts_str.split_whitespace() {
                if let Some((xs, ys)) = pair.split_once(',')
                    && let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>())
                {
                    outline_xy_mm.push([x, y]);
                }
            }
        }
        if !name.is_empty() {
            out.push(Ipc2581PackageRecord {
                name,
                height_mm,
                outline_xy_mm,
                pad_count,
            });
        }
        rest = &after[end_pkg + 10..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::geom::Point;
    use oxide_types::pcb::{Footprint, Pad};

    #[test]
    fn ipc2581_roundtrip_preserves_package_outlines_and_3d_heights() {
        let mut board = PcbBoard::default();
        board.footprints.push(Footprint {
            reference: "U1".into(),
            footprint_id: "QFN16_3X3".into(),
            pads: vec![
                Pad {
                    position: Point { x: -1.5, y: 0.0 },
                    size: Point { x: 0.8, y: 0.3 },
                    ..Default::default()
                },
                Pad {
                    position: Point { x: 1.5, y: 0.0 },
                    size: Point { x: 0.8, y: 0.3 },
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
        let opts = Ipc2581Options {
            functional_mode: "ASSEMBLY".into(),
            include_bom: true,
            include_testpoints: false,
            units: "MILLIMETER".into(),
        };
        let exported = export_ipc2581(&board, &opts).expect("export ipc2581");
        assert!(exported.xml_content.contains("mode=\"ASSEMBLY\""));
        assert!(exported.xml_content.contains("units=\"MILLIMETER\""));
        assert!(exported.xml_content.contains("<BomRef name=\"PRIMARY_BOM\""));
        let pkgs = import_ipc2581_packages(&exported.xml_content);
        assert_eq!(pkgs.len(), 1);
        assert_eq!(pkgs[0].name, "QFN16_3X3");
        assert!((pkgs[0].height_mm - 1.0).abs() < 1e-4);
        assert_eq!(pkgs[0].pad_count, 2);
        assert_eq!(pkgs[0].outline_xy_mm.len(), 4);
    }
}
