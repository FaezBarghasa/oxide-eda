//! Clean-room S-expression library-table registry parser (`fp-lib-table` / `sym-lib-table`).

use crate::sexpr::{SExpr, parse};

/// One entry in a symbol or footprint library table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibTableEntry {
    pub name: String,
    pub lib_type: String,
    pub uri: String,
    pub options: String,
    pub descr: String,
}

/// Parse an S-expression library table (`fp_lib_table` or `sym_lib_table`).
pub fn parse_lib_table(source: &str) -> Result<Vec<LibTableEntry>, String> {
    let root = parse(source).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in root.find_all("lib") {
        let field = |key: &str| -> String {
            item.find(key)
                .and_then(|c| c.items().get(1))
                .and_then(SExpr::as_atom)
                .unwrap_or("")
                .to_string()
        };
        let name = field("name");
        if !name.is_empty() {
            out.push(LibTableEntry {
                name,
                lib_type: field("type"),
                uri: field("uri"),
                options: field("options"),
                descr: field("descr"),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lib_table_entries() {
        let sample = r#"
(fp_lib_table
  (version 7)
  (lib (name "Power")(type "Standard")(uri "${PROJECT_DIR}/power.pretty")(options "")(descr "Power regs"))
  (lib (name "MCU")(type "Standard")(uri "${PROJECT_DIR}/mcu.pretty")(options "")(descr ""))
)
"#;
        let entries = parse_lib_table(sample).expect("parse ok");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "Power");
        assert_eq!(entries[0].uri, "${PROJECT_DIR}/power.pretty");
        assert_eq!(entries[1].name, "MCU");
    }
}
