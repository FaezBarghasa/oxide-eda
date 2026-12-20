//! P9 (Product parity B8) — System-level Block Diagram document model.
//!
//! A block diagram is the top-down architectural view: functional blocks
//! with interfaces and signal-flow connections, linked to schematic sheets.
//! It is the fifth document mode (after schematic, PCB, symbol, footprint).
//!
//! The canonical wire shape is pinned by
//! `crates/oxide-types/schemas/snxblock.schema.json` (schema-CI tested).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schematic::Point;

/// One functional block on a block diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub uuid: Uuid,
    /// Display name, e.g. `"PSU"`, `"STM32G4"`.
    pub name: String,
    /// Optional schematic sheet filename this block refines into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_sheet: Option<String>,
    /// Canvas position (top-left), mm.
    pub position: Point,
    /// Block size on canvas, mm.
    pub size: (f64, f64),
    /// Interface ports on this block.
    #[serde(default)]
    pub ports: Vec<BlockPort>,
    /// Free-form properties (rails, key specs, power budget).
    #[serde(default)]
    pub properties: Vec<(String, String)>,
}

/// One named port on a block, annotated with its protocol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockPort {
    pub name: String,
    /// Interface annotation: SPI / I2C / UART / USB / LVDS / POWER / ANALOG …
    pub protocol: String,
    pub direction: PortDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortDirection {
    Input,
    Output,
    Bidirectional,
}

/// A signal-flow connection between two block ports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockConnection {
    pub from_block: String,
    pub from_port: String,
    pub to_block: String,
    pub to_port: String,
    /// Protocol label on the wire, e.g. `"SPI"`, `"I2C"`, `"3V3"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

/// A whole block-diagram document (`.snxblock`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDiagram {
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default)]
    pub connections: Vec<BlockConnection>,
}

impl BlockDiagram {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            uuid: Uuid::new_v4(),
            name: name.into(),
            blocks: Vec::new(),
            connections: Vec::new(),
        }
    }

    /// Look up a block by name (first match).
    pub fn block(&self, name: &str) -> Option<&Block> {
        self.blocks.iter().find(|b| b.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_diagram_round_trips_json() {
        let mut d = BlockDiagram::new("sensor-node");
        d.blocks.push(Block {
            uuid: Uuid::new_v4(),
            name: "PSU".into(),
            linked_sheet: Some("psu.snxsch".into()),
            position: Point::new(10.0, 20.0),
            size: (40.0, 25.0),
            ports: vec![BlockPort {
                name: "VOUT".into(),
                protocol: "POWER".into(),
                direction: PortDirection::Output,
            }],
            properties: vec![("rail".into(), "3V3".into())],
        });
        d.blocks.push(Block {
            uuid: Uuid::new_v4(),
            name: "MCU".into(),
            linked_sheet: None,
            position: Point::new(100.0, 20.0),
            size: (40.0, 25.0),
            ports: vec![BlockPort {
                name: "VIN".into(),
                protocol: "POWER".into(),
                direction: PortDirection::Input,
            }],
            properties: Vec::new(),
        });
        d.connections.push(BlockConnection {
            from_block: "PSU".into(),
            from_port: "VOUT".into(),
            to_block: "MCU".into(),
            to_port: "VIN".into(),
            protocol: Some("3V3".into()),
        });

        let json = serde_json::to_string(&d).expect("serialise");
        let back: BlockDiagram = serde_json::from_str(&json).expect("deserialise");
        assert_eq!(back, d);
        assert_eq!(
            back.block("PSU").unwrap().linked_sheet.as_deref(),
            Some("psu.snxsch")
        );
    }
}
