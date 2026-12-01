import React, { useState, useCallback, useRef, useEffect } from 'react';
import { useProjectStore } from '../stores/projectStore';
import { Clip } from '../types/project';
import { invoke } from '@tauri-apps/api/core';

interface MediaPoolProps {
  onClipSelect?: (clipId: string) => void;
}

interface ThumbnailCache {
  [clipId: string]: string;
}

export const MediaPool: React.FC<MediaPoolProps> = ({ onClipSelect }) => {
  const { project, addClip, removeClip, updateClip } = useProjectStore();
  const [draggedItem, setDraggedItem] = useState<string | null>(null);
  const [thumbnailCache, setThumbnailCache] = useState<ThumbnailCache>({});
  const [showImportDialog, setShowImportDialog] = useState(false);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const clips = React.useMemo(() => {
    return project?.clips || [];
  }, [project]);

  const generateThumbnail = useCallback(async (clip: Clip): Promise<string> => {
    // Check cache first
    if (thumbnailCache[clip.id]) {
      return thumbnailCache[clip.id];
    }

    try {
      // Use Tauri invoke to generate thumbnail from video file
      const thumbnail = await invoke<string>('generate_thumbnail', {
        path: clip.path,
        time: clip.inPoint / clip.metadata.frameRate.split('/').reduce((a, b) => parseFloat(a) / parseFloat(b)),
        width: 160,
        height: 90
      });

      // Cache the thumbnail
      setThumbnailCache(prev => ({ ...prev, [clip.id]: thumbnail }));
      return thumbnail;
    } catch (error) {
      // Return placeholder on error
      return 'data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNjAgOTAiPjxyZWN0IHdpZHRoPSIxNjAiIGhlaWdodD0iOTAiIGZpbGw9IiMyYTIyM2UiLz48dGV4dCB4PSI4MCIgeT0iNDUiIGZvbnQtZmFtaWx5PSJBcmlhbCIgZm9udC1zaXplPSIxNCIgZmlsbD0id2hpdGUiIHRleHQtYW5jaG9yPSJtaWRkbGUiIGR5PSIuM2VtIj5Ob180aHVtYm5haWw8L3RleHQ+PC9zdmc+';
    }
  }, [thumbnailCache]);

  const handleDragStart = (e: React.DragEvent, clipId: string) => {
    e.dataTransfer.setData('application/clip-id', clipId);
    setDraggedItem(clipId);
  };

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    const clipId = e.dataTransfer.getData('application/clip-id');
    if (clipId) {
      // Handle reordering logic here
      console.log('Dropped clip:', clipId);
    }
    setDraggedItem(null);
  };

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(e.target.files || []);
    files.forEach(async (file) => {
      try {
        // Read file and add to project
        const clip: Clip = {
          id: crypto.randomUUID(),
          name: file.name,
          path: file.path || URL.createObjectURL(file),
          metadata: {
            width: 1920,
            height: 1080,
            bitDepth: 10,
            codec: 'unknown',
            durationSeconds: 0,
            frameRate: '24/1'
          },
          inPoint: 0,
          outPoint: 0,
          duration: 0
        };
        // Add to project store
        // This would need to be implemented in the store
      } catch (error) {
        console.error('Failed to add file:', error);
      }
    });
  };

  const handleImportClick = () => {
    fileInputRef.current?.click();
  };

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
  };

  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    const files = Array.from(e.dataTransfer.files);
    for (const file of files) {
      if (file.type.startsWith('video/')) {
        // Add to project
        console.log('Adding video file:', file.name);
      }
    }
  };

  if (!window) return null; // SSR check

  return (
    <div className="media-pool">
      <div className="media-pool-header">
        <h3>Media Pool</h3>
        <div className="media-pool-actions">
          <button className="btn-icon" onClick={handleImportClick} title="Import Media">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
              <polyline points="17 8 12 16 7 8"/>
              <line x1="12" y1="16" x2="12" y2="8"/>
            </svg>
            <span>Import</span>
          </button>
          <input
            ref={fileInputRef}
            type="file"
            multiple
            accept="video/*"
            onChange={handleFileSelect}
            className="hidden"
            id="file-import"
          />
        </div>
      </div>

      <div
        className="media-pool-grid"
        onDragOver={handleDragOver}
        onDrop={handleDrop}
      >
        {clips.length === 0 ? (
          <div className="media-pool-empty" onDragOver={(e) => e.preventDefault()} onDrop={handleDrop}>
            <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
              <rect x="2" y="2" width="20" height="20" rx="2" strokeWidth="1.5"/>
              <path d="M8 12l4 4 8-8"/>
            </svg>
            <p>Drag & drop video files here</p>
            <p className="hint">or click Import button</p>
          </div>
        ) : (
          clips.map((clip) => (
            <MediaPoolClip
              key={clip.id}
              clip={clip}
              thumbnail={thumbnailCache[clip.id]}
              onThumbnailLoad={(thumb) => setThumbnailCache(prev => ({ ...prev, [clip.id]: thumb }))}
              onSelect={() => onClipSelect?.(clip.id)}
              onDragStart={handleDragStart}
              onRemove={() => {
                // Remove clip from project
                // projectStore.removeClip(clip.id)
              }}
            />
          ))}
        }
      </div>
    </div>
  );
};

// Individual clip component
interface MediaPoolClipProps {
  clip: any; // Clip type
  thumbnail?: string;
  onThumbnailLoad?: (thumb: string) => void;
  onSelect?: () => void;
  onDragStart: (e: React.DragEvent, clipId: string) => void;
  onRemove: () => void;
}

const MediaPoolClip: React.FC<MediaPoolClipProps> = ({
  clip,
  thumbnail,
  onThumbnailLoad,
  onSelect,
  onDragStart,
  onRemove
}) => {
  const [isHovered, setIsHovered] = useState(false);
  const [thumbnailLoaded, setThumbnailLoaded] = useState(false);

  useEffect(() => {
    if (thumbnail && !thumbnailLoaded) {
      // Preload thumbnail
      const img = new Image();
      img.src = thumbnail;
      img.onload = () => setThumbnailLoaded(true);
    }
  }, [thumbnail, thumbnailLoaded]);

  return (
    <div
      className={`media-clip ${isHovered ? 'hovered' : ''}`}
      draggable
      onDragStart={(e) => onDragStart(e, clip.id)}
      onClick={onSelect}
      onMouseEnter={() => setIsHovered(true)}
      onMouseLeave={() => setIsHovered(false)}
    >
      <div className="clip-thumbnail">
        {thumbnailLoaded && thumbnail ? (
          <img src={thumbnail} alt={clip.name} loading="lazy" />
        ) : (
          <div className="thumbnail-placeholder">
            <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
              <rect x="2" y="2" width="20" height="20" rx="2" strokeWidth="1.5"/>
              <path d="M8 12l4 4 8-8"/>
            </svg>
          </div>
        )}
        <div className="clip-duration">{formatDuration(clip.duration)}</div>
      </div>
      <div className="clip-info">
        <div className="clip-name" title={clip.name}>{clip.name}</div>
        <div className="clip-meta">
          <span>{clip.metadata?.width}x{clip.metadata?.height}</span>
          <span>{clip.metadata.bitDepth}bit</span>
          <span>{clip.metadata.codec}</span>
        </div>
      </div>
      <button
        className="clip-remove"
        onClick={(e) => {
          e.stopPropagation();
          // onRemove()
        }}
        title="Remove from project"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
          <line x1="18" y1="6" x2="6" y2="18"/>
          <line x1="6" y1="6" x2="18" y2="18"/>
        </svg>
      </button>
    </div>
  );
};

function formatDuration(frames: number): string {
  const fps = 24; // Assume 24fps for display
  const totalSeconds = frames / 24;
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = Math.floor(totalSeconds % 60);
  const remainingFrames = frames % 24;

  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}.${remainingFrames.toString().padStart(2, '0')}`;
  }
  return `${minutes}:${seconds.toString().padStart(2, '0')}.${remainingFrames.toString().padStart(2, '0')}`;
}

export default MediaPool;