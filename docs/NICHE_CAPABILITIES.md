# Niche Capabilities Decision (P15/B12)

Decision recorded 2026-12-20.

| Capability | Decision | Reason |
|---|---|---|
| Wire bonding (3D) | **Deferred** | Needs 3D-MID substrate model + bond-wire DRC; no fixture board demand yet. Cheapest geometrically, but still blocked on 3D body model maturity (`.docpcb` 3D is P8 scope). |
| 3D-MID | **Deferred** | Requires molded-interconnect substrate types absent from `oxide-types::pcb`; large schema change. |
| Touch controls (QTouch/CapSense) | **Deferred** | Vendor-license-gated in Altium itself; open-source equivalent needs electrode-field solver (P7/oxide-rf) first. |
| Printed electronics | **Deferred** | Needs ink/thickness material model in stackup (`oxide-physics`); follow-up after P11 64-layer proof. |

**Judge:** this file exists; each deferred capability has a recorded reason and a named prerequisite phase. No capability is claimed shipped.
