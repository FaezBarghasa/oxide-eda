//! TopoFlow-GPU `wgpu` compute pipeline wrappers and WGSL shader bindings.

use bytemuck::{Pod, Zeroable};

pub const SHADER_FFT_RADIX2: &str = include_str!("../shaders/topoflow/fft_radix2.wgsl");
pub const SHADER_POISSON_ELECTROSTATIC: &str =
    include_str!("../shaders/topoflow/poisson_electrostatic.wgsl");
pub const SHADER_PDHG_STEP: &str = include_str!("../shaders/topoflow/pdhg_step.wgsl");
pub const SHADER_SINKHORN: &str = include_str!("../shaders/topoflow/sinkhorn.wgsl");
pub const SHADER_XPBD_PROJECT: &str = include_str!("../shaders/topoflow/xpbd_project.wgsl");

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SimParams {
    pub width: u32,
    pub height: u32,
    pub num_layers: u32,
    pub num_bundles: u32,
    pub tau: f32,
    pub sigma: f32,
    pub theta: f32,
    pub lambda_cap: f32,
    pub epsilon: f32,
    pub _pad: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ComponentPose {
    pub x: f32,
    pub y: f32,
    pub theta: f32,
    pub fixed: u32,
    pub w: f32,
    pub h: f32,
    pub power_w: f32,
    pub _pad: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct FftParams {
    pub n: u32,
    pub direction: f32,
    pub axis: u32,
    pub scale: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct PoissonParams {
    pub width: u32,
    pub height: u32,
    pub kappa: f32,
    pub _pad: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct PdhgParams {
    pub width: u32,
    pub height: u32,
    pub num_layers: u32,
    pub num_bundles: u32,
    pub tau: f32,
    pub sigma: f32,
    pub theta: f32,
    pub lambda_cap: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SinkhornParams {
    pub n_b: u32,
    pub epsilon: f32,
    pub iters: u32,
    pub _pad: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct XpbdConstraintGpu {
    pub node_a: u32,
    pub node_b: u32,
    pub min_dist: f32,
    pub compliance: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct XpbdParams {
    pub num_constraints: u32,
    pub _pad: [u32; 3],
}

/// Holds compiled `wgpu` compute pipelines for TopoFlow-GPU.
pub struct TopoFlowGpuPipelines {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub fft_pipeline: wgpu::ComputePipeline,
    pub poisson_pipeline: wgpu::ComputePipeline,
    pub pdhg_pipeline: wgpu::ComputePipeline,
    pub sinkhorn_pipeline: wgpu::ComputePipeline,
    pub xpbd_pipeline: wgpu::ComputePipeline,
}

impl TopoFlowGpuPipelines {
    /// Initialize `wgpu` device, queue, and compile all 5 TopoFlow WGSL compute pipelines.
    pub fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .map_err(|e| format!("no wgpu adapter available: {e}"))?;

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("topoflow-gpu"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("failed to create wgpu device: {e}"))?;

        let compile = |label: &str, wgsl: &str| -> wgpu::ComputePipeline {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };

        Ok(Self {
            fft_pipeline: compile("topoflow-fft-radix2", SHADER_FFT_RADIX2),
            poisson_pipeline: compile("topoflow-poisson", SHADER_POISSON_ELECTROSTATIC),
            pdhg_pipeline: compile("topoflow-pdhg", SHADER_PDHG_STEP),
            sinkhorn_pipeline: compile("topoflow-sinkhorn", SHADER_SINKHORN),
            xpbd_pipeline: compile("topoflow-xpbd", SHADER_XPBD_PROJECT),
            device,
            queue,
        })
    }
}
