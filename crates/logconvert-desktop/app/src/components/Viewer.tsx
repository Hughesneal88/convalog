import React, { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useProjectStore } from '../stores/projectStore';
import { GradeParams } from '../types/project';

interface ViewerProps {
  width?: number;
  height?: number;
  onFrameUpdate?: (frameData: ImageData) => void;
}

export const Viewer: React.FC<ViewerProps> = ({
  width = 1920,
  height = 1080,
  onFrameUpdate
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [currentTime, setCurrentTime] = useState(0);
  const [duration, setDuration] = useState(0);
  const [fps, setFps] = useState(0);
  const [isConnected, setIsConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [proxyScale, setProxyScale] = useState(0.25);

  const canvasRef = useRef<HTMLCanvasElement>(null);
  const animationFrameRef = useRef<number | null>(null);
  const lastFrameTimeRef = useRef<number>(0);
  const frameCountRef = useRef(0);
  const lastFpsUpdateRef = useRef<number>(Date.now());

  const { project } = useProjectStore();

  // Initialize WebGPU context
  const initializeWebGPU = useCallback(async () => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    try {
      // Check WebGPU support
      if (!navigator.gpu) {
        throw new Error('WebGPU not supported in this browser');
      }

      const adapter = await navigator.gpu.requestAdapter({
        powerPreference: 'high-performance'
      });

      if (!adapter) {
        throw new Error('No suitable GPU adapter found');
      }

      const device = await adapter.requestDevice({
        requiredFeatures: ['texture-compression-bc'],
        requiredLimits: {
          maxTextureDimension2D: 8192,
          maxComputeWorkgroupStorageSize: 16384,
        }
      });

      const context = canvas.getContext('webgpu');
      if (!context) {
        throw new Error('Failed to get WebGPU context');
      }

      const device = adapter.requestDevice({
        requiredFeatures: [],
        requiredLimits: {}
      });

      const format = navigator.gpu.getPreferredCanvasFormat();
      context.configure({
        device,
        format,
        alphaMode: 'opaque',
      });

      // Load shader
      const shaderModule = device.createShaderModule({
        code: await (await fetch('/shaders/preview_shader.wgsl')).text()
      });

      // Create pipeline
      // ... pipeline creation logic

      setIsConnected(true);
    } catch (error) {
      console.error('WebGPU initialization failed:', error);
      setError(`WebGPU initialization failed: ${error}`);
    }
  }, []);

  // Initialize on mount
  useEffect(() => {
    initializeWebGPU();

    // Handle window resize
    const handleResize = () => {
      const canvas = canvasRef.current;
      if (canvas) {
        canvas.width = canvas.clientWidth * window.devicePixelRatio;
        canvas.height = canvas.clientHeight * window.devicePixelRatio;
      }
    };

    window.addEventListener('resize', handleResize);
    handleResize();

    return () => {
      window.removeEventListener('resize', handleResize);
    };
  }, []);

  // Animation loop
  useEffect(() => {
    if (!isPlaying) return;

    const animate = (timestamp: number) => {
      if (!isPlaying) return;

      // Calculate FPS
      frameCountRef.current++;
      const now = Date.now();
      if (now - lastFpsUpdateRef.current >= 1000) {
        setFps(frameCountRef.current);
        frameCountRef.current = 0;
        lastFpsUpdateRef.current = now;
      }

      // Render frame
      renderFrame(timestamp);

      // Schedule next frame
      animationFrameRef.current = requestAnimationFrame(animate);
    };

    animationFrameRef.current = requestAnimationFrame(animate);

    return () => {
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
    };
  }, [isPlaying]);

  // Render a single frame
  const renderFrame = useCallback(async (timestamp: number) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    // This would call the WebGPU compute shader
    // For now, we'll simulate with canvas 2D
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Clear canvas
    ctx.clearRect(0, 0, canvas.width, canvas.height);

    // Draw placeholder
    ctx.fillStyle = '#1a1a2e';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Draw test pattern
    const time = Date.now() / 1000;
    const gradient = ctx.createLinearGradient(0, 0, canvas.width, canvas.height);
    gradient.addColorStop(0, `hsl(${(time * 50) % 360}, 70%, 50%)`);
    gradient.addColorStop(1, `hsl(${(time * 50 + 180) % 360}, 70%, 50%)`);
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Draw grid
    ctx.strokeStyle = 'rgba(255,255,255,0.1)';
    ctx.lineWidth = 1;
    for (let x = 0; x < canvas.width; x += 50) {
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, canvas.height);
      ctx.stroke();
    }
    for (let y = 0; y < canvas.height; y += 50) {
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();
    }

    // Draw timecode
    ctx.fillStyle = 'white';
    ctx.font = '24px monospace';
    ctx.fillText(`${Math.floor(currentTime / 3600).toString().padStart(2, '0')}:${Math.floor((currentTime % 3600) / 60).toString().padStart(2, '0')}:${Math.floor(currentTime % 60).toString().padStart(2, '0')}`, 20, 40);

    // Update current time if playing
    if (isPlaying) {
      setCurrentTime(prev => prev + 1/24); // Assume 24fps
    }

    // Call frame update callback
    if (onFrameUpdate) {
      const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
      onFrameUpdate(imageData);
    }
  }, [isPlaying]);

  const handlePlay = () => {
    setIsPlaying(true);
  };

  const handlePause = () => {
    setIsPlaying(false);
  };

  const handleSeek = (time: number) => {
    setCurrentTime(time);
  };

  const handleProxyScaleChange = (scale: number) => {
    setProxyScale(scale);
  };

  // Handle file drop
  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    const files = Array.from(e.dataTransfer.files);
    if (files.length > 0) {
      const file = files[0];
      if (file.type.startsWith('video/')) {
        const url = URL.createObjectURL(file);
        setInputPath(url);
      }
    }
  }, []);

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
  };

  return (
    <div className="viewer" onDragOver={handleDragOver} onDrop={handleDrop}>
      <div className="viewer-toolbar">
        <div className="viewer-controls">
          <button className="btn-icon" onClick={handlePlay} disabled={isPlaying} title="Play">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
              <polygon points="5 3 19 12 5 21"/>
            </svg>
          </button>
          <button className="btn-icon" onClick={handlePause} disabled={!isPlaying} title="Pause">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
              <rect x="6" y="4" width="4" height="16"/>
              <rect x="14" y="4" width="4" height="16"/>
            </svg>
          </button>
          <button className="btn-icon" onClick={() => handleSeek(0)} title="Jump to Start">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
              <polygon points="11 19 18 12 11 5"/>
              <polygon points="5 19 12 12 5 5"/>
            </svg>
          </button>
          <button className="btn-icon" onClick={() => handleSeek(Math.max(0, currentTime - 10))} title="Back 10s">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
              <path d="M11 18V6a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h2"/>
              <path d="M22 12a10 10 0 0 1-10 10"/>
            </svg>
          </button>
          <button className="btn-icon" onClick={() => handleSeek(currentTime + 10)} title="Forward 10s">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
              <path d="M13 18V6a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h2"/>
              <path d="M2 12a10 10 0 0 1 10-10"/>
            </svg>
          </button>
        </div>

        <div className="viewer-timecode">
          <span>{formatTimecode(currentTime)}</span>
          <input
            type="range"
            min="0"
            max={duration || 100}
            value={currentTime}
            onChange={(e) => handleSeek(parseFloat(e.target.value))}
            className="timeline-slider"
          />
          <span>{formatTimecode(duration)}</span>
        </div>

        <div className="viewer-settings">
          <label>
            <span>Proxy:</span>
            <select
              value={proxyScale}
              onChange={(e) => handleProxyScaleChange(parseFloat(e.target.value))}
            >
              <option value={0.125}>1/8</option>
              <option value={0.25}>1/4</option>
              <option value={0.5}>1/2</option>
              <option value={1}>Full</option>
            </select>
          </label>

          <label>
            <input
              type="checkbox"
              checked={false}
              onChange={(e) => { /* Toggle scopes */ }}
            />
            Scopes
          </label>

          <label>
            <input
              type="checkbox"
              checked={false}
              onChange={(e) => { /* Toggle LUT */ }}
            />
            LUT
          </label>

          <span className="fps-counter">FPS: {fps}</span>
        </div>
      </div>

      <div className="viewer-canvas-container" onDrop={handleDrop} onDragOver={(e) => e.preventDefault()}>
        <canvas
          ref={canvasRef}
          className="viewer-canvas"
          width={1920}
          height={1080}
          style={{
            width: '100%',
            height: '100%',
            backgroundColor: '#1a1a2e'
          }}
        />
        {error && <div className="viewer-error">{error}</div>}
      </div>

      <div className="viewer-status">
        <span>{isConnected ? 'WebGPU Connected' : 'WebGPU Not Connected'}</span>
        <span>{width}x{height}</span>
        <span>{proxyScale * 100}% Proxy</span>
      </div>
    </div>
  );
};

export default Viewer;

// Utility function
function formatTimecode(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const seconds = Math.floor(seconds % 60);
  const frames = Math.round((seconds % 1) * 24);
  return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}:${frames.toString().padStart(2, '0')}`;
}