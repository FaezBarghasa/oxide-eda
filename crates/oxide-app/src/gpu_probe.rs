//! Out-of-process GPU backend probe & crash sentinel.
//!
//! Adapted from `HakanSeven12/OpenCADStudio` v2026.53.0
//! (`crates/ocs_render/src/gpu_backend.rs`, GPL-3.0-or-later).

use oxide_gfx::wgpu;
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
    pub wire_shader_bytes: usize,
}

impl ProbeCapabilities {
    pub fn from_limits(backend: &'static str, max_storage_buffers_per_shader_stage: u32) -> Self {
        let selected_shader = oxide_renderer::shaders::wire_shader_for_storage_limit(
            max_storage_buffers_per_shader_stage,
        );
        Self {
            backend,
            max_storage_buffers_per_shader_stage,
            needs_compat_renderer: max_storage_buffers_per_shader_stage < STORAGE_BUFFERS_NEEDED,
            wire_shader_bytes: selected_shader.len(),
        }
    }
}

/// Run a real `wgpu` adapter & limits probe for the requested backend (`vulkan`, `gl`, `dx12`).
pub fn run_real_probe(backend_name: &str) -> Result<ProbeCapabilities, String> {
    let (label, backends) = match backend_name.to_ascii_lowercase().as_str() {
        "dx12" => ("dx12", wgpu::Backends::DX12),
        "gl" => ("gl", wgpu::Backends::GL),
        "vulkan" => ("vulkan", wgpu::Backends::VULKAN),
        other => return Err(format!("unknown GPU backend: {other}")),
    };

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends,
        ..Default::default()
    });
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|e| format!("failed to build probe runtime: {e}"))?;
    let adapter = rt
        .block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
        }))
        .map_err(|e| format!("no {label} adapter available: {e}"))?;

    let limits = adapter.limits();
    Ok(ProbeCapabilities::from_limits(
        label,
        limits.max_storage_buffers_per_shader_stage,
    ))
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

    pub fn arm(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&self.path, b"starting")
    }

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
    fn probe_capabilities_selects_real_wire_shader_by_storage_limit() {
        let caps_low = ProbeCapabilities::from_limits("gl", 0);
        assert!(caps_low.needs_compat_renderer);
        assert_eq!(
            caps_low.wire_shader_bytes,
            oxide_renderer::shaders::BLOCK_WIRE_COMPAT_WGSL.len()
        );
        let caps_ok = ProbeCapabilities::from_limits("vulkan", 4);
        assert!(!caps_ok.needs_compat_renderer);
        assert_eq!(
            caps_ok.wire_shader_bytes,
            oxide_renderer::shaders::BLOCK_WIRE_STORAGE_WGSL.len()
        );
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
