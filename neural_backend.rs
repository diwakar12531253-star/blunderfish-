/// Neural network backend implementations
/// Interfaces for different acceleration backends (CPU, GPU, TPU)

use crate::neural::{NeuralNetwork, NetworkOutput};

pub trait Backend {
    fn infer(&self, input: &[f32]) -> NetworkOutput;
    fn batch_infer(&self, inputs: &[&[f32]]) -> Vec<NetworkOutput>;
    fn name(&self) -> &str;
    fn supports_fp16(&self) -> bool;
    fn supports_int8(&self) -> bool;
}

/// Auto-selects best available backend
pub struct AutoBackend {
    backend_type: BackendType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendType {
    Cpu,
    Sycl,
    OpenCl,
    Cuda,
    Vulkan,
}

impl AutoBackend {
    pub fn new() -> Self {
        // Detect available backends and select best
        let backend_type = Self::detect_best_backend();
        AutoBackend { backend_type }
    }

    fn detect_best_backend() -> BackendType {
        // Try in order of preference
        if Self::has_cuda() {
            BackendType::Cuda
        } else if Self::has_sycl() {
            BackendType::Sycl
        } else if Self::has_opencl() {
            BackendType::OpenCl
        } else if Self::has_vulkan() {
            BackendType::Vulkan
        } else {
            BackendType::Cpu
        }
    }

    fn has_cuda() -> bool {
        // Check for CUDA availability
        false
    }

    fn has_sycl() -> bool {
        // Check for SYCL availability
        false
    }

    fn has_opencl() -> bool {
        // Check for OpenCL availability
        false
    }

    fn has_vulkan() -> bool {
        // Check for Vulkan availability
        false
    }

    pub fn get_backend_name(&self) -> &'static str {
        match self.backend_type {
            BackendType::Cpu => "CPU",
            BackendType::Sycl => "SYCL",
            BackendType::OpenCl => "OpenCL",
            BackendType::Cuda => "CUDA",
            BackendType::Vulkan => "Vulkan",
        }
    }
}

impl Default for AutoBackend {
    fn default() -> Self {
        Self::new()
    }
}
