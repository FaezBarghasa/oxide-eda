//! Project Options: ErrorReporting, ConnectionMatrix, NetIdentifierScope, ClassGeneration, and DocStatus.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ErrorLevel {
    #[default]
    NoReport,
    Warning,
    Error,
    FatalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PinElectricalType {
    Input = 0,
    Io = 1,
    Output = 2,
    OpenCollector = 3,
    Passive = 4,
    HiZ = 5,
    OpenEmitter = 6,
    Power = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NetIdentifierScope {
    #[default]
    Automatic,
    Flat,
    Hierarchical,
    Global,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DocStatus {
    #[default]
    Clean,
    Modified,
    Unsaved,
    OutOfSync,
}

/// 8x8 pin-type-by-pin-type ERC Connection Matrix matching Altium Designer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionMatrix {
    pub cells: [[ErrorLevel; 8]; 8],
}

impl Default for ConnectionMatrix {
    fn default() -> Self {
        let mut cells = [[ErrorLevel::NoReport; 8]; 8];
        // Output-to-Output and Output-to-Power are FatalError by default.
        cells[PinElectricalType::Output as usize][PinElectricalType::Output as usize] =
            ErrorLevel::FatalError;
        cells[PinElectricalType::Output as usize][PinElectricalType::Power as usize] =
            ErrorLevel::FatalError;
        cells[PinElectricalType::Power as usize][PinElectricalType::Output as usize] =
            ErrorLevel::FatalError;
        Self { cells }
    }
}

impl ConnectionMatrix {
    pub fn get(&self, a: PinElectricalType, b: PinElectricalType) -> ErrorLevel {
        self.cells[a as usize][b as usize]
    }

    pub fn set(&mut self, a: PinElectricalType, b: PinElectricalType, level: ErrorLevel) {
        self.cells[a as usize][b as usize] = level;
        self.cells[b as usize][a as usize] = level;
    }

    pub fn cycle(&mut self, a: PinElectricalType, b: PinElectricalType) -> ErrorLevel {
        let next = match self.get(a, b) {
            ErrorLevel::NoReport => ErrorLevel::Warning,
            ErrorLevel::Warning => ErrorLevel::Error,
            ErrorLevel::Error => ErrorLevel::FatalError,
            ErrorLevel::FatalError => ErrorLevel::NoReport,
        };
        self.set(a, b, next);
        next
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ClassGeneration {
    pub generate_component_classes: bool,
    pub generate_net_classes_for_buses: bool,
    pub generate_rooms_for_sheets: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProjectOptions {
    pub net_identifier_scope: NetIdentifierScope,
    pub connection_matrix: ConnectionMatrix,
    pub class_generation: ClassGeneration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_matrix_defaults_and_cycle_are_symmetric() {
        let mut matrix = ConnectionMatrix::default();
        assert_eq!(
            matrix.get(PinElectricalType::Output, PinElectricalType::Output),
            ErrorLevel::FatalError
        );
        assert_eq!(
            matrix.get(PinElectricalType::Input, PinElectricalType::Output),
            ErrorLevel::NoReport
        );
        let next = matrix.cycle(PinElectricalType::Input, PinElectricalType::Output);
        assert_eq!(next, ErrorLevel::Warning);
        assert_eq!(
            matrix.get(PinElectricalType::Output, PinElectricalType::Input),
            ErrorLevel::Warning
        );
    }
}
