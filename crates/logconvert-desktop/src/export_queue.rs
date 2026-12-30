use logconvert_core::error::{LogConvertError, Result};
use logconvert_core::pipeline::{ConversionPipeline, ConversionResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex, RwLock};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportJob {
    pub id: Uuid,
    pub pipeline: ConversionPipeline,
    pub status: JobStatus,
    pub progress: f32,
    pub result: Option<ConversionResult>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportQueueConfig {
    pub max_concurrent_jobs: usize,
    pub retry_count: u32,
    pub timeout_seconds: u64,
}

impl Default for ExportQueueConfig {
    fn default() -> Self {
        Self {
            max_concurrent_jobs: 2,
            retry_count: 3,
            timeout_seconds: 3600,
        }
    }
}

pub struct ExportQueue {
    config: ExportQueueConfig,
    jobs: Arc<RwLock<HashMap<Uuid, ExportJob>>>,
    sender: mpsc::UnboundedSender<ExportJob>,
    receiver: Arc<Mutex<mpsc::UnboundedReceiver<ExportJob>>>,
}

impl ExportQueue {
    pub fn new(config: ExportQueueConfig) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        Self {
            config,
            jobs: Arc::new(RwLock::new(HashMap::new())),
            sender,
            receiver: Arc::new(Mutex::new(receiver)),
        }
    }

    pub async fn add_job(&self, pipeline: ConversionPipeline) -> Result<Uuid> {
        let job_id = Uuid::new_v4();
        let job = ExportJob {
            id: job_id,
            pipeline,
            status: JobStatus::Pending,
            progress: 0.0,
            result: None,
            error: None,
        };

        {
            let mut jobs = self.jobs.write().await;
            jobs.insert(job_id, job.clone());
        }

        self.sender
            .send(job)
            .map_err(|_| LogConvertError::Internal("Failed to queue job".to_string()))?;

        Ok(job_id)
    }

    pub async fn get_job(&self, job_id: Uuid) -> Option<ExportJob> {
        let jobs = self.jobs.read().await;
        jobs.get(&job_id).cloned()
    }

    pub async fn list_jobs(&self) -> Vec<ExportJob> {
        let jobs = self.jobs.read().await;
        jobs.values().cloned().collect()
    }

    pub async fn cancel_job(&self, job_id: Uuid) -> Result<()> {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(&job_id) {
            job.status = JobStatus::Cancelled;
            Ok(())
        } else {
            Err(LogConvertError::NotFound(format!("Job {} not found", job_id)))
        }
    }

    pub async fn subscribe_progress(&mut self) -> mpsc::UnboundedReceiver<(Uuid, f32)> {
        let (tx, rx) = mpsc::unbounded_channel();
        let jobs = self.jobs.clone();
        let config = self.config.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(500));
            loop {
                interval.tick().await;
                let jobs = jobs.read().await;
                for (id, job) in jobs.iter() {
                    if job.status == JobStatus::Running {
                        let _ = tx.send((*id, job.progress));
                    }
                }
                if jobs.is_empty() {
                    break;
                }
            }
            let _ = config;
        });

        rx
    }

    pub async fn start_worker(&self) {
        let receiver = self.receiver.clone();
        let jobs = self.jobs.clone();
        let max_concurrent = self.config.max_concurrent_jobs;

        tokio::spawn(async move {
            let semaphore = Arc::new(tokio::sync::Semaphore::new(max_concurrent));
            let mut rx = receiver.lock().await;
            while let Some(job) = rx.recv().await {
                let jobs = jobs.clone();
                let sem = semaphore.clone();
                tokio::spawn(async move {
                    let _permit = sem.acquire().await.unwrap();
                    let job_id = job.id;

                    // Update status to running
                    {
                        let mut jobs = jobs.write().await;
                        if let Some(j) = jobs.get_mut(&job_id) {
                            j.status = JobStatus::Running;
                        }
                    }

                    // Run conversion
                    let pipeline = job.pipeline.clone();
                    let result = logconvert_core::pipeline::convert(pipeline).await;

                    // Update job with result
                    {
                        let mut jobs = jobs.write().await;
                        if let Some(j) = jobs.get_mut(&job_id) {
                            match result {
                                Ok(r) => {
                                    j.status = JobStatus::Completed;
                                    j.progress = 1.0;
                                    j.result = Some(r);
                                }
                                Err(e) => {
                                    j.status = JobStatus::Failed;
                                    j.error = Some(e.to_string());
                                }
                            }
                        }
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_add_job() {
        let queue = ExportQueue::new(ExportQueueConfig::default());
        let pipeline = ConversionPipeline::default();
        let job_id = queue.add_job(pipeline).await.unwrap();
        let job = queue.get_job(job_id).await.unwrap();
        assert_eq!(job.status, JobStatus::Pending);
    }
}
