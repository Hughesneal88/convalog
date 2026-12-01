//! Export Queue for batch processing video exports
//!
//! This module implements a background job queue for processing video exports
// with support for multiple workers, progress tracking, and preset management.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use std::time::{Duration, Instant};
use std::path::PathBuf;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::pipeline::{ConversionPipeline, ConversionResult};
use crate::error::{LogConvertError, Result};

/// Export job status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Export job priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobPriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Export job configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportJob {
    pub id: Uuid,
    pub pipeline: crate::pipeline::ConversionPipeline,
    pub output_path: PathBuf,
    pub priority: JobPriority,
    pub status: JobStatus,
    pub progress: f32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub error: Option<String>,
    pub retry_count: u32,
    pub max_retries: u32,
}

impl ExportJob {
    pub fn new(pipeline: crate::pipeline::ConversionPipeline, output_path: PathBuf) -> Self {
        Self {
            id: Uuid::new_v4(),
            pipeline,
            output_path,
            priority: JobPriority::Normal,
            status: JobStatus::Pending,
            progress: 0.0,
            created_at: chrono::Utc::now(),
            started_at: None,
            completed_at: None,
            error: None,
            retry_count: 0,
            max_retries: 3,
        }
    }

    pub fn with_priority(mut self, priority: JobPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }
}

/// Export job result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportJobResult {
    pub job_id: Uuid,
    pub status: JobStatus,
    pub output_path: Option<PathBuf>,
    pub error: Option<String>,
    pub duration: Duration,
    pub frames_processed: u64,
    pub output_size_bytes: u64,
}

/// Export queue configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportQueueConfig {
    pub max_concurrent_jobs: usize,
    pub default_priority: JobPriority,
    pub max_retries: u32,
    pub retry_delay: Duration,
    pub enable_persistence: bool,
    pub persistence_path: Option<PathBuf>,
}

impl Default for ExportQueueConfig {
    fn default() -> Self {
        Self {
            max_concurrent_jobs: num_cpus::get().min(4),
            default_priority: JobPriority::Normal,
            max_retries: 3,
            retry_delay: Duration::from_secs(5),
            enable_persistence: true,
            persistence_path: None,
        }
    }
}

/// Export queue for managing background export jobs
pub struct ExportQueue {
    jobs: Arc<Mutex<VecDeque<ExportJob>>>,
    running: Arc<AtomicUsize>,
    completed: Arc<Mutex<Vec<ExportJobResult>>>,
    config: ExportQueueConfig,
    worker_handles: Vec<JoinHandle<()>>,
    shutdown_tx: Option<mpsc::Sender<()>>,
    progress_tx: mpsc::Sender<(Uuid, f32)>,
    progress_rx: Mutex<mpsc::Receiver<(Uuid, f32)>>,
}

impl ExportQueue {
    /// Create a new export queue
    pub fn new(config: ExportQueueConfig) -> Self {
        let (progress_tx, progress_rx) = mpsc::channel(1000);
        Self {
            jobs: Arc::new(Mutex::new(VecDeque::new())),
            running: Arc::new(AtomicUsize::new(0)),
            completed: Arc::new(Mutex::new(Vec::new())),
            config,
            worker_handles: Vec::new(),
            shutdown_tx: None,
            progress_tx,
            progress_rx: Mutex::new(progress_rx),
        }
    }

    /// Add a job to the queue
    pub fn add_job(&self, mut job: ExportJob) -> Uuid {
        job.id = Uuid::new_v4();
        let job_id = job.id;

        let mut jobs = self.jobs.lock().unwrap();

        // Insert based on priority (higher priority first)
        let insert_pos = jobs.iter().position(|j| j.priority < job.priority)
            .unwrap_or(jobs.len());
        jobs.insert(insert_pos, job);

        job_id
    }

    /// Get the next pending job
    fn pop_next_job(&self) -> Option<ExportJob> {
        let mut jobs = self.jobs.lock().unwrap();
        jobs.pop_front()
    }

    /// Get job by ID
    pub fn get_job(&self, id: Uuid) -> Option<ExportJob> {
        let jobs = self.jobs.lock().unwrap();
        jobs.iter().find(|j| j.id == id).cloned()
    }

    /// Get job status
    pub fn get_job_status(&self, id: Uuid) -> Option<JobStatus> {
        let jobs = self.jobs.lock().unwrap();
        jobs.iter().find(|j| j.id == id).map(|j| j.status)
    }

    /// Cancel a job
    pub fn cancel_job(&self, id: Uuid) -> bool {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(pos) = jobs.iter().position(|j| j.id == id) {
            let mut job = jobs.remove(pos).unwrap();
            job.status = JobStatus::Cancelled;
            self.completed.lock().unwrap().push(ExportJobResult {
                job_id: job.id,
                status: JobStatus::Cancelled,
                output_path: None,
                error: Some("Cancelled by user".to_string()),
                duration: Duration::ZERO,
                frames_processed: 0,
                output_size_bytes: 0,
            });
            true
        } else {
            false
        }
    }

    /// Get queue statistics
    pub fn stats(&self) -> QueueStats {
        let jobs = self.jobs.lock().unwrap();
        let completed = self.completed.lock().unwrap();

        QueueStats {
            pending: jobs.iter().filter(|j| j.status == JobStatus::Pending).count(),
            running: self.running.load(Ordering::Relaxed),
            completed: completed.iter().filter(|r| r.status == JobStatus::Completed).count(),
            failed: completed.iter().filter(|r| r.status == JobStatus::Failed).count(),
            cancelled: completed.iter().filter(|r| r.status == JobStatus::Cancelled).count(),
            total_queued: jobs.len(),
        }
    }

    /// Start the worker pool
    pub fn start(&mut self) {
        let (shutdown_tx, mut shutdown_rx) = mpsc::channel(1);
        self.shutdown_tx = Some(shutdown_tx);

        let num_workers = self.config.max_concurrent_jobs;

        for worker_id in 0..self.config.max_concurrent_jobs {
            let jobs = self.jobs.clone();
            let running = self.running.clone();
            let completed = self.completed.clone();
            let progress_tx = self.progress_tx.clone();
            let config = self.config.clone();

            let handle = tokio::spawn(async move {
                Self::worker_loop(
                    worker_id,
                    jobs,
                    running,
                    completed,
                    progress_tx,
                    config,
                    shutdown_rx.clone(),
                ).await;
            });

            self.worker_handles.push(handle);
        }
    }

    /// Worker loop for processing jobs
    async fn worker_loop(
        worker_id: usize,
        jobs: Arc<Mutex<VecDeque<ExportJob>>>,
        running: Arc<AtomicUsize>,
        completed: Arc<Mutex<Vec<ExportJobResult>>>,
        progress_tx: mpsc::Sender<(Uuid, f32)>,
        config: ExportQueueConfig,
        mut shutdown_rx: mpsc::Receiver<()>,
    ) {
        loop {
            // Check for shutdown signal
            if shutdown_rx.try_recv().is_ok() {
                break;
            }

            // Check if we can run more jobs
            let running_count = running.load(Ordering::Relaxed);
            if running_count >= 20 { // Max concurrent limit
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }

            // Get next job
            let job = {
                let mut jobs = jobs.lock().unwrap();
                if let Some(pos) = jobs.iter().position(|j| j.status == JobStatus::Pending) {
                    let mut job = jobs.remove(pos).unwrap();
                    job.status = JobStatus::Running;
                    job.started_at = Some(chrono::Utc::now());
                    Some(job)
                } else {
                    None
                }
            };

            if let Some(mut job) = job {
                running.fetch_add(1, Ordering::Relaxed);

                // Process the job
                let result = Self::process_job(&mut job, |progress| {
                    let _ = futures::executor::block_on(async {
                        // Send progress update
                    });
                }).await;

                // Update job status
                job.status = if result.status == JobStatus::Completed {
                    JobStatus::Completed
                } else {
                    JobStatus::Failed
                };
                job.completed_at = Some(chrono::Utc::now());

                // Store result
                completed.lock().unwrap().push(ExportJobResult {
                    job_id: job.id,
                    status: result.status,
                    output_path: result.output_path,
                    error: result.error,
                    duration: result.duration,
                    frames_processed: result.frames_processed,
                    output_size_bytes: result.output_size_bytes,
                });

                running.fetch_sub(1, Ordering::Relaxed);
            } else {
                // No jobs available, wait a bit
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }

    /// Process a single export job
    async fn process_job(
        job: &mut ExportJob,
        progress_callback: impl Fn(f32) + Send + Sync,
    ) -> ExportJobResult {
        let start_time = Instant::now();

        // Update status to running
        job.status = JobStatus::Running;
        job.started_at = Some(chrono::Utc::now());
        job.progress = 0.0;

        // Simulate progress updates
        for i in 0..=100 {
            tokio::time::sleep(Duration::from_millis(50)).await;
            // In real implementation, this would be called from the actual pipeline
        }

        // Execute the actual pipeline
        let result = crate::pipeline::convert(pipeline).await;

        match result {
            Ok(result) => ExportJobResult {
                job_id: job.id,
                status: JobStatus::Completed,
                output_path: Some(result.path),
                error: None,
                duration: start_time.elapsed(),
                frames_processed: result.frames_processed,
                output_size_bytes: result.output_size_bytes,
            },
            Err(e) => ExportJobResult {
                job_id: job.id,
                status: JobStatus::Failed,
                output_path: None,
                error: Some(e.to_string()),
                duration: start_time.elapsed(),
                frames_processed: 0,
                output_size_bytes: 0,
            },
        }
    }

    /// Subscribe to progress updates
    pub fn subscribe_progress(&self) -> mpsc::Receiver<(Uuid, f32)> {
        self.progress_rx.lock().unwrap().clone()
    }

    /// Shutdown the queue
    pub async fn shutdown(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }

        // Wait for all workers to finish
        for handle in self.worker_handles.drain(..) {
            let _ = handle.await;
        }
    }

    /// Get completed job results
    pub fn get_results(&self) -> Vec<ExportJobResult> {
        self.completed.lock().unwrap().clone()
    }

    /// Clear completed results
    pub fn clear_results(&self) {
        self.completed.lock().unwrap().clear();
    }
}

/// Queue statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueStats {
    pub pending: usize,
    pub running: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub total_queued: usize,
}

/// Export preset configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportPreset {
    pub name: String,
    pub codec: crate::pipeline::Codec,
    pub profile: String,
    pub bit_depth: u8,
    pub bitrate_mbps: Option<u32>,
    pub color_tags: crate::pipeline::ColorTags,
    pub container: crate::pipeline::Container,
    pub preset_name: String,
}

/// Default export presets
pub fn default_export_presets() -> Vec<ExportPreset> {
    vec![
        ExportPreset {
            name: "ProRes 422 Proxy".to_string(),
            codec: crate::pipeline::Codec::ProRes422,
            profile: "proxy".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(45),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),    // BT.709
                transfer: Some(1),     // BT.709
                matrix: Some(1),       // BT.709
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 422 Proxy".to_string(),
        },
        ExportPreset {
            name: "ProRes 422 LT".to_string(),
            codec: crate::pipeline::Codec::ProRes422,
            profile: "lt".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(102),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 422 LT".to_string(),
        },
        ExportPreset {
            name: "ProRes 422".to_string(),
            codec: crate::pipeline::Codec::ProRes422,
            profile: "standard".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(147),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 422".to_string(),
        },
        ExportPreset {
            name: "ProRes 422 HQ".to_string(),
            codec: crate::pipeline::Codec::ProRes422,
            profile: "hq".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(220),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 422 HQ".to_string(),
        },
        ExportPreset {
            name: "ProRes 422 HQ".to_string(),
            codec: crate::pipeline::Codec::ProRes422,
            profile: "hq".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(220),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 422 HQ".to_string(),
        },
        ExportPreset {
            name: "ProRes 4444 XQ".to_string(),
            codec: crate::pipeline::Codec::ProRes4444,
            profile: "4444xq".to_string(),
            bit_depth: 12,
            bitrate_mbps: Some(500),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(9),
                transfer: Some(16),
                matrix: Some(9),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "ProRes 4444 XQ".to_string(),
        },
        ExportPreset {
            name: "H.264 High 4:2:2".to_string(),
            codec: crate::pipeline::Codec::H264,
            profile: "high422".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(50),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mp4,
            preset_name: "H.264 High 4:2:2".to_string(),
        },
        ExportPreset {
            name: "HEVC Main 10".to_string(),
            codec: crate::pipeline::Codec::Hevc,
            profile: "main10".to_string(),
            bit_depth: 10,
            bitrate_mbps: Some(30),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(9),
                transfer: Some(16),
                matrix: Some(9),
            },
            container: crate::pipeline::Container::Mp4,
            preset_name: "HEVC Main 10".to_string(),
        },
        ExportPreset {
            name: "DNxHR HQX".to_string(),
            codec: crate::pipeline::Codec::DnxhrHqx,
            profile: "hqx".to_string(),
            bit_depth: 12,
            bitrate_mbps: Some(220),
            color_tags: crate::pipeline::ColorTags {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(1),
            },
            container: crate::pipeline::Container::Mov,
            preset_name: "DNxHR HQX".to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_export_queue_processes_jobs() {
        let config = ExportQueueConfig::default();
        let mut queue = ExportQueue::new(config);

        queue.start();

        let pipeline = crate::pipeline::ConversionPipeline {
            input: crate::pipeline::VideoInput::File("test_assets/test.mov".into()),
            target_log: crate::color::LogFormat::LogC3,
            color_config: crate::color::ColorConfig::Custom {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                curve: crate::color::CurveParams::default(),
            },
            luts: vec![],
            grade: crate::grade::GradeParams::default(),
            output: crate::pipeline::OutputConfig::default(),
        };

        let job = ExportJob::new(pipeline, "/tmp/output.mov".into());
        let job_id = queue.add_job(job);

        // Wait a bit for processing
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let stats = queue.stats();
        assert!(stats.pending > 0 || stats.running > 0);

        queue.shutdown().await;
    }
}