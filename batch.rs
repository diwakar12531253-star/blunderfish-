/// Batch processing for neural network inference
/// Lc0-style batch splitting for efficiency

use crate::neural::NetworkOutput;
use std::sync::{Arc, Mutex};

/// Batch of positions to evaluate together
pub struct Batch {
    pub positions: Vec<Vec<f32>>, // Encoded board positions
    pub outputs: Vec<NetworkOutput>,
    pub batch_size: usize,
}

impl Batch {
    pub fn new(batch_size: usize) -> Self {
        Batch {
            positions: Vec::with_capacity(batch_size),
            outputs: Vec::with_capacity(batch_size),
            batch_size,
        }
    }

    /// Add a position to the batch
    pub fn add_position(&mut self, position: Vec<f32>) -> Result<(), String> {
        if self.positions.len() >= self.batch_size {
            return Err("Batch is full".to_string());
        }
        self.positions.push(position);
        Ok(())
    }

    /// Check if batch is ready for inference
    pub fn is_full(&self) -> bool {
        self.positions.len() == self.batch_size
    }

    pub fn size(&self) -> usize {
        self.positions.len()
    }

    pub fn clear(&mut self) {
        self.positions.clear();
        self.outputs.clear();
    }
}

/// Batch splitting strategy (from Lc0)
pub struct BatchSplitter {
    batch_size: usize,
    max_batches: usize,
}

impl BatchSplitter {
    pub fn new(batch_size: usize) -> Self {
        BatchSplitter {
            batch_size,
            max_batches: 32,
        }
    }

    /// Split positions into optimal batch sizes
    pub fn split_positions(&self, positions: &[Vec<f32>]) -> Vec<Batch> {
        let mut batches = Vec::new();
        let mut current_batch = Batch::new(self.batch_size);

        for pos in positions {
            if current_batch.is_full() {
                batches.push(current_batch);
                current_batch = Batch::new(self.batch_size);
            }
            let _ = current_batch.add_position(pos.clone());
        }

        if !current_batch.positions.is_empty() {
            batches.push(current_batch);
        }

        batches
    }

    /// Configure batch size dynamically
    pub fn optimize_batch_size(&mut self, gpu_memory_mb: usize) {
        // Adjust batch size based on available GPU memory
        self.batch_size = (gpu_memory_mb / 50).max(1).min(512);
    }
}

impl Default for BatchSplitter {
    fn default() -> Self {
        Self::new(32)
    }
}

/// Thread-safe batch queue for async processing
pub struct BatchQueue {
    batches: Arc<Mutex<Vec<Batch>>>,
}

impl BatchQueue {
    pub fn new() -> Self {
        BatchQueue {
            batches: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn enqueue(&self, batch: Batch) {
        if let Ok(mut q) = self.batches.lock() {
            q.push(batch);
        }
    }

    pub fn dequeue(&self) -> Option<Batch> {
        if let Ok(mut q) = self.batches.lock() {
            if !q.is_empty() {
                Some(q.remove(0))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.batches.lock().map(|q| q.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for BatchQueue {
    fn default() -> Self {
        Self::new()
    }
}
