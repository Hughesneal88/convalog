import React, { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ProgressBar } from './ProgressBar';
import { ExportJob, JobStatus, JobPriority, ExportPreset, QueueStats } from '../types/export';

interface ExportQueueProps {
  onClose?: () => void;
}

interface ExportJobUI {
  id: string;
  name: string;
  status: JobStatus;
  progress: number;
  priority: string;
  outputPath: string;
  createdAt: string;
  startedAt?: string;
  completedAt?: string;
  error?: string;
  framesProcessed: number;
  outputSize: number;
}

const statusColors: Record<string, string> = {
  pending: 'var(--warning)',
  running: 'var(--accent)',
  completed: 'var(--success)',
  failed: 'var(--error)',
  cancelled: 'var(--text-secondary)',
};

const priorityColors: Record<string, string> = {
  low: 'var(--text-secondary)',
  normal: 'var(--text-primary)',
  high: 'var(--warning)',
  critical: 'var(--error)',
};

export const ExportQueue: React.FC<ExportQueueProps> = ({ onClose }) => {
  const [jobs, setJobs] = useState<Array<{
    id: string;
    name: string;
    status: JobStatus;
    progress: number;
    priority: string;
    outputPath: string;
    createdAt: string;
    startedAt?: string;
    completedAt?: string;
    error?: string;
    framesProcessed: number;
    outputSize: number;
  }>>([]);

  const [stats, setStats] = useState({
    pending: 0,
    running: 0,
    completed: 0,
    failed: 0,
    cancelled: 0,
    totalQueued: 0,
  });

  const [selectedJob, setSelectedJob] = useState<string | null>(null);
  const [showNewJobDialog, setShowNewJobDialog] = useState(false);
  const [isProcessing, setIsProcessing] = useState(false);

  // Fetch jobs and stats on mount and periodically
  useEffect(() => {
    fetchJobs();
    fetchStats();

    const interval = setInterval(() => {
      fetchJobs();
      fetchStats();
    }, 2000);

    return () => clearInterval(interval);
  }, []);

  const fetchJobs = useCallback(async () => {
    try {
      const jobs = await invoke<Array<{
        id: string;
        name: string;
        status: JobStatus;
        progress: number;
        priority: string;
        output_path: string;
        created_at: string;
        started_at?: string;
        completed_at?: string;
        error?: string;
        frames_processed: number;
        output_size: number;
      }>('get_export_jobs');
      setJobs(jobs);
    } catch (error) {
      console.error('Failed to fetch jobs:', error);
    }
  }, []);

  const fetchStats = useCallback(async () => {
    try {
      const stats = await invoke<{
        pending: number;
        running: number;
        completed: number;
        failed: number;
        cancelled: number;
        total_queued: number;
      }>('get_export_queue_stats');
      setStats(stats);
    } catch (error) {
      console.error('Failed to fetch stats:', error);
    }
  }, []);

  const handleAddJob = async (jobData: {
    input_path: string;
    output_path: string;
    target_log: string;
    preset: string;
    codec?: string;
    container?: string;
    bit_depth: number;
    priority: string;
  }) => {
    try {
      await invoke('add_export_job', jobData);
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to add job:', error);
    }
  };

  const handleCancelJob = async (jobId: string) => {
    try {
      await invoke('cancel_export_job', { job_id: jobId });
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to cancel job:', error);
    }
  };

  const handleRetryJob = async (jobId: string) => {
    try {
      await invoke('retry_export_job', { job_id: jobId });
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to retry job:', error);
    }
  };

  const handleRemoveJob = async (jobId: string) => {
    if (!window.confirm('Are you sure you want to remove this job?')) return;
    try {
      await invoke('remove_export_job', { job_id: jobId });
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to remove job:', error);
    }
  };

  const handleRetryFailed = async () => {
    try {
      await invoke('retry_failed_jobs');
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to retry failed jobs:', error);
    }
  };

  const handleClearCompleted = async () => {
    if (!window.confirm('Remove all completed jobs from the queue?')) return;
    try {
      await invoke('clear_completed_jobs');
      fetchJobs();
      fetchStats();
    } catch (error) {
      console.error('Failed to clear completed jobs:', error);
    }
  };

  const handlePauseQueue = async () => {
    try {
      await invoke('pause_export_queue');
      fetchStats();
    } catch (error) {
      console.error('Failed to pause queue:', error);
    }
  };

  const handleResumeQueue = async () => {
    try {
      await invoke('resume_export_queue');
      fetchStats();
    } catch (error) {
      console.error('Failed to resume queue:', error);
    }
  };

  const formatDuration = (seconds: number): string => {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = Math.floor(seconds % 60);
    return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
  };

  const formatBytes = (bytes: number): string => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
  };

  const formatDate = (dateStr: string): string => {
    return new Date(dateStr).toLocaleString();
  };

  const getStatusColor = (status: JobStatus) => statusColors[status] || 'var(--text-secondary)';

  const getPriorityColor = (priority: string) => priorityColors[priority] || 'var(--text-secondary)';

  return (
    <div className="export-queue">
      <div className="export-queue-header">
        <div className="queue-header">
          <h2>Export Queue</h2>
          <div className="queue-stats">
            <span className={`stat ${stats.pending > 0 ? 'pending' : ''}`}>
              <span className="stat-value">{stats.pending}</span>
              <span className="stat-label">Pending</span>
            </span>
            <span className={`stat ${stats.running > 0 ? 'running' : ''}`}>
              <span className="stat-value">{stats.running}</span>
              <span className="stat-label">Running</span>
            </span>
            <span className={`stat ${stats.completed > 0 ? 'completed' : ''}`}>
              <span className="stat-value">{stats.completed}</span>
              <span className="stat-label">Completed</span>
            </span>
            <span className={`stat ${stats.failed > 0 ? 'failed' : ''}`}>
              <span className="stat-value">{stats.failed}</span>
              <span className="stat-label">Failed</span>
            </span>
          </div>
        </div>

        <div className="queue-toolbar">
          <button className="btn-primary" onClick={() => setShowAddJobDialog(true)}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="12" y1="5" x2="12" y2="19"/>
              <line x1="5" y1="12" x2="19" y2="12"/>
            </svg>
            Add Job
          </button>
          <button className="btn-secondary" onClick={handleRetryFailed}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M1 4v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-1v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-4"/>
            </svg>
            Retry Failed
          </button>
          <button className="btn-secondary" onClick={handleClearCompleted}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <polyline points="3 6 5 6 21 6"/>
              <path d="M19 6v14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h10"/>
              <line x1="10" y1="11" x2="10" y2="17"/>
              <line x1="14" y1="11" x2="14" y2="17"/>
            </svg>
            Clear Completed
          </button>
        </div>
      </div>

      <div className="job-list">
        {jobs.length === 0 ? (
          <div className="empty-state">
            <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
              <polyline points="17 8 12 16 7 8"/>
              <line x1="12" y1="16" x2="12" y2="8"/>
            </svg>
            <h3>No export jobs</h3>
            <p>Click "Add Job" to create your first export job</p>
            <button className="btn-primary" onClick={() => setShowNewJobDialog(true)}>
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <line x1="12" y1="5" x2="12" y2="19"/>
                <line x1="5" y1="12" x2="19" y2="12"/>
              </svg>
              Add Your First Job
            </button>
          </div>
        ) : (
          <div className="job-list">
            {jobs.map((job) => (
              <JobRow
                key={job.id}
                job={job}
                onSelect={setSelectedJob}
                onCancel={handleCancelJob}
                onRetry={handleRetryJob}
                onRemove={handleRemoveJob}
                isSelected={selectedJob === job.id}
              />
            ))}
          </div>
        )}

        {selectedJob && (
          <JobDetailPanel
            job={jobs.find(j => j.id === selectedJob)!}
            onClose={() => setSelectedJob(null)}
            onCancel={handleCancelJob}
            onRetry={handleRetryJob}
            onRemove={handleRemoveJob}
          )}
        )}

      {showAddJobDialog && (
        <AddJobDialog
          onClose={() => setShowNewJobDialog(false)}
          onSubmit={handleAddJob}
        />
      )}
    </div>
  );
}

// Job row component
const JobRow: React.FC<{
  job: any;
  onSelect: (id: string) => void;
  onCancel: (id: string) => void;
  onRetry: (id: string) => void;
  onRemove: (id: string) => void;
  isSelected: boolean;
}> = ({ job, onSelect, onCancel, onRetry, onRemove, isSelected }) => {
  const statusColor = statusColors[job.status] || 'var(--text-secondary)';
  const priorityColor = priorityColors[job.priority] || 'var(--text-secondary)';

  return (
    <div
      className={`job-row ${selected ? 'selected' : ''}`}
      onClick={() => onSelect(job.id)}
      style={{ borderLeftColor: statusColor }}
    >
      <div className="job-status-indicator" style={{ backgroundColor: statusColor }} />
      <div className="job-info">
        <div className="job-name">{job.name}</div>
        <div className="job-meta">
          <span className="job-priority" style={{ color: priorityColors[job.priority] }}>
            {job.priority}
          </span>
          <span className="job-status" style={{ color: statusColor }}>
            {job.status}
          </span>
          <span className="job-progress">
            {job.progress > 0 && job.status === 'running' && `${Math.round(job.progress)}%`}
          </span>
        </div>
      </div>
      <div className="job-meta">
        <span className="job-output">{job.outputPath.split('/').pop() || job.outputPath}</span>
        <span className="job-time">
          {job.completedAt ? `Completed ${formatDate(job.completedAt)}` :
            job.startedAt ? `Started ${formatDate(job.startedAt)}` :
            `Queued ${formatDate(job.createdAt)}`}
        </span>
      </div>
      <div className="job-actions">
        {job.status === 'running' && (
          <button className="btn-icon btn-sm" onClick={(e) => { e.stopPropagation(); onCancel(job.id); }} title="Cancel">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"/>
              <line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
          </button>
        )}
        {job.status === 'failed' && (
          <button className="btn-icon btn-sm" onClick={(e) => { e.stopPropagation(); onRetry(job.id); }} title="Retry">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M1 4v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-1v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-4"/>
            </svg>
          </button>
        )}
        {job.status === 'completed' && (
          <button className="btn-icon btn-sm" onClick={() => { /* open output folder */ }} title="Open output folder">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 1-2 2H8"/>
              <polyline points="14 2 14 8 20 8"/>
            </svg>
          </button>
        )}
        <button
          className="btn-icon btn-sm btn-danger"
          onClick={(e) => { e.stopPropagation(); onRemove(job.id); }}
          title="Remove"
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <line x1="18" y1="6" x2="6" y2="18"/>
            <line x1="6" y1="6" x2="18" y2="18"/>
          </svg>
        </button>
      </div>
    </div>
  );
};

const formatDuration = (seconds: number): string => {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);
  return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
};

const formatBytes = (bytes: number): string => {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
};

const formatDate = (dateStr: string): string => {
  return new Date(dateStr).toLocaleString();
};

export default ExportQueue;