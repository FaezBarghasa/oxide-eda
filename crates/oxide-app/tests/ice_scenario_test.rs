//! `.ice` scenario replay suite (iced-ai-tools pillar 1b — iced_tester).
//!
//! Every `tests/ice_scenarios/*.ice` file is a recorded end-to-end user
//! journey: viewport + emulator mode in the metadata header, then a
//! sequence of `click` / `type` / `expect` instructions. The runner
//! replays them against the **real** `Oxide` daemon program in an
//! `iced_test::Emulator` — the same program the desktop binary runs —
//! so a scenario passes only if the live widget tree produces the
//! clicked targets and the expected texts.
//!
//! Recording new scenarios: build with the `record-scenarios` feature
//! (`cargo run -p oxide-app --features record-scenarios`); the attached
//! tester UI captures interactions into `.ice` files (the `iced` crate's
//! `tester` feature wires `iced_tester::attach` into `Daemon::run`).

use oxide_app::app::{Message, Oxide};

#[test]
fn ice_scenarios_replay() {
    let daemon = iced::daemon(Oxide::new, Oxide::update, Oxide::view);
    let _: fn(&mut Oxide, Message) -> iced::Task<Message> = Oxide::update;
    iced_test::run(daemon, "tests/ice_scenarios")
        .expect("every .ice scenario in tests/ice_scenarios must replay");
}
