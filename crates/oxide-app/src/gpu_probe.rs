//! Out-of-process GPU backend probe & crash sentinel.
//!
//! Adapted from `HakanSeven12/OpenCADStudio` v2026.53.0
//! (`crates/ocs_render/src/gpu_backend.rs`, GPL-3.0-or-later).
//!
//! Prevents driver hangs or `panic = "abort"` crashes in Vulkan/DX12/GLES
//! initialization from killing the main application on startup.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// Hidden CLI flag passed to short-lived probe child processes.
pub const PROBE_ARG: &str = "--gpu-probe";
/// Maximum time allowed for a single backend probe before treating the driver as hung.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
/// Minimum storage buffers needed per shader stage for full GPU path.
pub const STORAGE_BUFFERS_NEEDED: u32 = 1;

/// Candidate `wgpu` backends in platform preference order.
pub fn candidate_backends() -> Vec<&'static str> {
    if cfg!(target_os = "windows") {
        vec!["dx12", "vulkan", "gl"]
    } else if cfg!(target_os = "linux") {
        vec!["vulkan", "gl"]
    } else {
        Vec::new()
    }
}

/// Capabilities reported by a passing GPU probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeCapabilities {
    pub backend: &'static str,
    pub max_storage_buffers_per_shader_stage: u32,
    pub needs_compat_renderer: bool,
}

impl ProbeCapabilities {
    pub fn from_limits(backend: &'static str, max_storage_buffers_per_shader_stage: u32) -> Self {
        Self {
            backend,
            max_storage_buffers_per_shader_stage,
            needs_compat_renderer: max_storage_buffers_per_shader_stage < STORAGE_BUFFERS_NEEDED,
        }
    }
}

/// Tracks whether the previous launch survived initial GPU rendering.
pub struct CrashSentinel {
    path: PathBuf,
}

impl CrashSentinel {
    pub fn new(config_dir: &Path, backend: &str) -> Self {
        Self {
            path: config_dir.join(format!("gpu_sentinel_{backend}.flag")),
        }
    }

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    /// Arm the sentinel before initializing the GPU backend.
    pub fn arm(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&self.path, b"starting")
    }

    /// Mark the sentinel cleared after the first successful frame.
    pub fn clear(&self) -> std::io::Result<()> {
        if self.path.exists() {
            std::fs::remove_file(&self.path)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_capabilities_flags_compat_mode_without_storage_buffers() {
        let caps_low = ProbeCapabilities::from_limits("gl", 0);
        assert!(caps_low.needs_compat_renderer);
        let caps_ok = ProbeCapabilities::from_limits("vulkan", 4);
        assert!(!caps_ok.needs_compat_renderer);
    }

    #[test]
    fn crash_sentinel_arm_and_clear_round_trip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sentinel = CrashSentinel::new(dir.path(), "vulkan");
        assert!(!sentinel.exists());
        sentinel.arm().expect("arm");
        assert!(sentinel.exists());
        sentinel.clear().expect("clear");
        assert!(!sentinel.exists());
    }
}
