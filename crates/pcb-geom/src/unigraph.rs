//! Clean-room net/graph registration matching AD26 `unigraph.dll` observable semantics.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetNodeKind {
    Pad,
    Object,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetNode {
    pub kind: NetNodeKind,
    pub net_id: u32,
    pub pad_number: Option<u32>,
}

/// Exact AD26 `unigraph.dll` topology mode switch.
pub fn topology_mode(kind: u32) -> u32 {
    match kind {
        0 => 0x41,
        1 => 0x21,
        2 => 0x11,
        3..=5 => 0x02,
        6 => 0x04,
        _ => 0x1001,
    }
}

pub fn register_with_net(kind: u32, net_id: u32, pad_number: Option<u32>) -> NetNode {
    NetNode {
        kind: if kind == 2 {
            NetNodeKind::Pad
        } else {
            NetNodeKind::Object
        },
        net_id,
        pad_number: if kind == 2 { pad_number } else { None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unigraph_mode_switch_and_registration_match_ad26_parity() {
        assert_eq!(topology_mode(0), 0x41);
        assert_eq!(topology_mode(1), 0x21);
        assert_eq!(topology_mode(2), 0x11);
        assert_eq!(topology_mode(4), 0x02);
        assert_eq!(topology_mode(6), 0x04);
        assert_eq!(topology_mode(99), 0x1001);

        let pad = register_with_net(2, 7, Some(14));
        assert_eq!(pad.kind, NetNodeKind::Pad);
        assert_eq!(pad.pad_number, Some(14));

        let obj = register_with_net(1, 7, Some(14));
        assert_eq!(obj.kind, NetNodeKind::Object);
        assert_eq!(obj.pad_number, None);
    }
}
