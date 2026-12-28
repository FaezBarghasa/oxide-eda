//! Parser for Altium pipe-delimited property list records.

use std::collections::HashMap;

use byteorder::{LittleEndian, ReadBytesExt};

use crate::error::AltiumImportError;

/// A parsed Altium property record with typed getters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AltiumRecord {
    pub properties: HashMap<String, String>,
}

impl AltiumRecord {
    pub fn new() -> Self {
        Self {
            properties: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }

    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.parse::<i64>().ok())
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| {
            let s = v.trim();
            let num_str = s
                .trim_end_matches(|c: char| c.is_alphabetic() || c == '%')
                .trim();
            num_str.parse::<f64>().ok()
        })
    }

    pub fn get_bool(&self, key: &str) -> bool {
        matches!(
            self.get(key),
            Some("TRUE") | Some("true") | Some("1") | Some("T")
        )
    }

    /// Convert Altium DXP internal coordinate (or coordinate with mm/mil/in unit) to mm.
    pub fn get_coord_mm(&self, key: &str) -> Option<f64> {
        let val_str = self.get(key)?.trim();
        if let Some(s) = val_str.strip_suffix("mm") {
            s.trim().parse::<f64>().ok()
        } else if let Some(s) = val_str.strip_suffix("mil") {
            s.trim().parse::<f64>().ok().map(|v| v * 0.0254)
        } else if let Some(s) = val_str.strip_suffix("in") {
            s.trim().parse::<f64>().ok().map(|v| v * 25.4)
        } else {
            // In Altium schematics/PCB DXP internal coordinates, raw numbers are typically in 1-mil units (1 mil = 0.0254 mm)
            val_str.parse::<f64>().ok().map(|val| val * 0.0254)
        }
    }

    /// Convert Altium schematic DXP coordinate (10-mil units -> mm).
    pub fn get_sch_coord_mm(&self, key: &str) -> Option<f64> {
        let val_str = self.get(key)?.trim();
        if let Some(s) = val_str.strip_suffix("mm") {
            s.trim().parse::<f64>().ok()
        } else if let Some(s) = val_str.strip_suffix("mil") {
            s.trim().parse::<f64>().ok().map(|v| v * 0.0254)
        } else if let Some(s) = val_str.strip_suffix("in") {
            s.trim().parse::<f64>().ok().map(|v| v * 25.4)
        } else {
            val_str.parse::<f64>().ok().map(|val| val * 0.254)
        }
    }

    /// Parse a single pipe-delimited string (e.g. `|RECORD=1|LOCATION.X=100|...`) into an [`AltiumRecord`].
    pub fn from_pipe_str(s: &str) -> Self {
        let mut properties = HashMap::new();
        for item in s.split('|') {
            if let Some((k, v)) = item.split_once('=') {
                // Binary-stream records NUL-terminate their final
                // value ("Y2=220\0"); without trimming, that field's
                // numeric parse fails and e.g. every RECORD=27 wire
                // lost its second point, falling back to an invented
                // diagonal segment (LcdKey2V1 stray-wire defect, P2).
                let v = v.trim().trim_matches('\0').trim();
                properties.insert(k.trim().trim_matches('\0').to_uppercase(), v.to_string());
            }
        }
        Self { properties }
    }
}

/// Parse an entire stream of length-prefixed pipe-delimited records.
pub fn parse_record_stream(data: &[u8]) -> Result<Vec<AltiumRecord>, AltiumImportError> {
    let mut records = Vec::new();
    let mut cursor = 0;

    while cursor < data.len() {
        if cursor + 4 > data.len() {
            // Check if remaining bytes are plain text
            let remaining = String::from_utf8_lossy(&data[cursor..]);
            if remaining.contains('|') {
                records.push(AltiumRecord::from_pipe_str(&remaining));
            }
            break;
        }

        let raw_len = (&data[cursor..cursor + 4]).read_u32::<LittleEndian>()?;
        let len = (raw_len & 0x00FF_FFFF) as usize;
        cursor += 4;

        if len == 0 || cursor + len > data.len() {
            // Try fallback text scan if length prefix is invalid
            let text = String::from_utf8_lossy(&data[cursor - 4..]);
            for chunk in text.split('\0') {
                if chunk.contains('|') {
                    records.push(AltiumRecord::from_pipe_str(chunk));
                }
            }
            break;
        }

        let record_bytes = &data[cursor..cursor + len];
        cursor += len;

        let s = String::from_utf8_lossy(record_bytes);
        if s.contains('|') {
            records.push(AltiumRecord::from_pipe_str(&s));
        }
    }

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P2 regression: binary records NUL-terminate the final value;
    /// numeric getters must not choke on it.
    #[test]
    fn nul_terminated_final_value_parses() {
        let rec = AltiumRecord::from_pipe_str("|RECORD=27|X1=800|Y1=220|X2=730|Y2=220\0");
        assert_eq!(rec.get_sch_coord_mm("X1"), Some(800.0 * 0.254));
        assert_eq!(rec.get_sch_coord_mm("Y2"), Some(220.0 * 0.254));
        assert_eq!(rec.get("Y2"), Some("220"));
    }
}
