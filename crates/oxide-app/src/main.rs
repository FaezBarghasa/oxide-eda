//! Oxide EDA — AI-first electronics design automation.
//!
//! Thin binary entrypoint. The real implementation lives in the
//! library face (`lib.rs`) so integration tests can drive
//! dispatchers without spinning up the iced runtime.

use oxide_app::app::Oxide;
use oxide_app::{diagnostics, fonts, gpu_probe};

const IOSEVKA_REGULAR: &[u8] = include_bytes!("../assets/fonts/Iosevka-Regular.ttf");
const IOSEVKA_BOLD: &[u8] = include_bytes!("../assets/fonts/Iosevka-Bold.ttf");
const ROBOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/Roboto-Bold.ttf");

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("oxide {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "oxide {} — AI-first electronics design automation\n\n\
             USAGE:\n    oxide [OPTIONS] [FILE...]\n\n\
             OPTIONS:\n    -V, --version    Print version and exit\n    -h, --help       Print help and exit\n\n\
             SUPPORTED FILES:\n    .oxprj, .oxsch, .oxpcb, .oxlib, .snxprj, .kicad_pro, .kicad_sch, .kicad_pcb, .PrjPCB, .PrjPcb, .SchDoc, .PcbDoc, .SchLib, .PcbLib, .IntLib",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|a| a == gpu_probe::PROBE_ARG) {
        let backend = args.get(pos + 1).map(String::as_str).unwrap_or("vulkan");
        match gpu_probe::run_real_probe(backend) {
            Ok(caps) => {
                println!(
                    "probe_ok backend={} max_storage_buffers={} compat={} wire_shader_bytes={}",
                    caps.backend,
                    caps.max_storage_buffers_per_shader_stage,
                    caps.needs_compat_renderer,
                    caps.wire_shader_bytes
                );
                return Ok(());
            }
            Err(err) => {
                eprintln!("probe_fail backend={backend} error={err}");
                std::process::exit(1);
            }
        }
    }

    if let Err(error) = diagnostics::init_logging() {
        eprintln!("[oxide] failed to initialize logging: {error:#}");
    }

    // Read the persisted UI font preference (defaults to "Roboto").
    let ui_font_name = fonts::read_ui_font_pref();

    iced::daemon(Oxide::new, Oxide::update, Oxide::view)
        .title(Oxide::title)
        .theme(Oxide::theme)
        .subscription(Oxide::subscription)
        // Iosevka — schematic / PCB canvas text (monospace, tuned for EDA).
        .font(IOSEVKA_REGULAR)
        .font(IOSEVKA_BOLD)
        // Roboto — UI chrome (panels, toolbars, menus, dialogs).
        .font(ROBOTO_REGULAR)
        .font(ROBOTO_BOLD)
        // iced_aw bundled icon font — used by ColorPicker (Cancel / OK
        // glyphs) and other iced_aw widgets. Without this their action
        // buttons render as empty rectangles.
        .font(iced_aw::ICED_AW_FONT_BYTES)
        // Default UI font resolves through the Preferences-panel pick. When
        // it matches a bundled family ("Roboto" / "Iosevka") iced uses the
        // embedded TTF directly; otherwise it falls back to a system font.
        .default_font(iced::Font::with_name(Box::leak(
            ui_font_name.into_boxed_str(),
        )))
        .run()
}
