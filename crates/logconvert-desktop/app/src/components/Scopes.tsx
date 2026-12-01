import React, { useState, useRef, useEffect, useCallback, useMemo } from 'react';
import { invoke } from '@tauri-apps/api/core';

type ScopeType = 'waveform' | 'vectorscope' | 'histogram' | 'cie';

interface ScopesProps {
  frameData?: ImageData;
  width?: number;
  height?: number;
}

const Scopes: React.FC = () => {
  const [activeScope, setActiveScope] = useState<ScopeType>('waveform');
  const [settings, setSettings] = useState({
    waveform: { mode: 'luma', scale: 'ire', filter: 'none' },
    vectorscope: { mode: '75%', zoom: 1, showSkinTone: true, showAxes: true },
    histogram: { mode: 'rgb', scale: 'log', normalize: false },
    cie: { showGamut: 'rec709', showWhitePoint: true, showPlanckian: true }
  };
  const [isPlaying, setIsPlaying] = useState(false);
  const [frameRate, setFrameRate] = useState(0);

  const canvasRefs = useRef<{
    waveform: HTMLCanvasElement | null;
    vectorscope: HTMLCanvasElement | null;
    histogram: HTMLCanvasElement | null;
    cie: HTMLCanvasElement | null;
  }>({
    waveform: null,
    vectorscope: null,
    histogram: null,
    cie: null
  });

  const animationFrameRef = useRef<number | null>(null);
  const frameCountRef = useRef(0);
  const lastFpsUpdateRef = useRef<number>(Date.now());

  // Initialize WebGPU/WebGL contexts for scopes
  const initializeScopeContexts = useCallback(async () => {
    // Would initialize WebGPU/WebGL contexts for each scope
    // For now, we'll use 2D canvas as fallback
  }, []);

  useEffect(() => {
    initializeScopeContexts();
  }, [initializeScopeContexts]);

  // Animation loop for real-time scopes
  useEffect(() => {
    const animate = (timestamp: number) => {
      frameCountRef.current++;
      const now = Date.now();
      if (now - lastFpsUpdateRef.current >= 1000) {
        setFrameRate(frameCountRef.current);
        frameCountRef.current = 0;
        lastFpsUpdateRef.current = now;
      }

      drawScopes();

      requestAnimationFrame(animate);
    };

    requestAnimationFrame(animate);

    return () => {
      cancelAnimationFrame(animationFrameRef.current);
    };
  }, []);

  const drawScopes = useCallback(() => {
    if (activeScope === 'waveform' || activeScope === 'all') {
      drawWaveform();
    }
    if (activeScope === 'vectorscope' || activeScope === 'all') {
      drawVectorscope();
    }
    if (activeScope === 'histogram' || activeScope === 'all') {
      drawHistogram();
    }
    if (activeScope === 'cie' || activeScope === 'all') {
      drawCIE();
    }
  }, [activeScope]);

  const drawWaveform = useCallback(() => {
    const canvas = waveformCanvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;

    // Clear
    ctx.fillStyle = '#0a0a0a';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Draw grid
    ctx.strokeStyle = 'rgba(255,255,255,0.05)';
    ctx.lineWidth = 1;
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * canvas.height;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();

      const x = (i / 10) * canvas.width;
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, canvas.height);
      ctx.stroke();
    }

    // IRE scale markers
    ctx.fillStyle = 'rgba(255,255,255,0.3)';
    ctx.font = '10px monospace';
    ctx.textAlign = 'right';
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * canvas.height;
      const ire = 100 - i * 10;
      ctx.fillText(`${ire}`, 35, y + 3);
    }

    // Draw IRE scale lines
    ctx.strokeStyle = 'rgba(255,255,255,0.1)';
    ctx.lineWidth = 1;
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * canvas.height;
      ctx.beginPath();
      ctx.moveTo(50, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();
    }

    // Draw IRE labels
    ctx.fillStyle = 'rgba(255,255,255,0.5)';
    ctx.font = '10px monospace';
    ctx.textAlign = 'right';
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * canvas.height;
      const ire = 100 - i * 10;
      ctx.fillText(`${ire}`, 35, y + 3);
    }

    // Draw waveform data (placeholder - would use actual frame data)
    // Draw test pattern
    ctx.strokeStyle = '#4ade80';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let x = 0; x < canvas.width; x += 2) {
      const t = (x / canvas.width) * Math.PI * 4;
      const y = Math.sin(x * 0.02 + Date.now() / 500) * 100 + Math.sin(x * 0.02) * 50;
      const yPx = canvas.height / 2 - y * 2;
      if (x === 0) {
        ctx.moveTo(x, yPx);
      } else {
        ctx.lineTo(x, yPx);
      }
    }
    ctx.stroke();

    // Draw IRE reference lines
    ctx.strokeStyle = 'rgba(255,255,255,0.3)';
    ctx.lineWidth = 1;
    [0, 0.25, 0.5, 0.75, 1].forEach(ratio => {
      const y = canvas.height * (1 - ratio);
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();
    }

    // IRE labels
    ctx.fillStyle = 'rgba(255,255,255,0.5)';
    ctx.font = '10px monospace';
    ctx.textAlign = 'right';
    [100, 75, 50, 25, 0].forEach((ire, i) => {
      const y = (i / 4) * canvas.height;
      ctx.fillText(`${ire}`, 40, y + 3);
    });
  }, []);

  const drawVectorscope = useCallback(() => {
    const canvas = canvasRefs.current.vectorscope;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;
    const centerX = width / 2;
    const centerY = height / 2;
    const radius = Math.min(width, height) / 2 - 20;

    // Clear
    ctx.fillStyle = '#0a0a0a';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Draw graticule
    ctx.strokeStyle = 'rgba(255,255,255,0.1)';
    ctx.lineWidth = 1;

    // Concentric circles
    [0.25, 0.5, 0.75, 1.0].forEach(ratio => {
      const r = radius * ratio;
      ctx.beginPath();
      ctx.arc(centerX, centerY, r, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Crosshair
    ctx.strokeStyle = 'rgba(255,255,255,0.2)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(centerX, 0);
    ctx.lineTo(centerX, height);
    ctx.moveTo(0, centerY);
    ctx.lineTo(width, centerY);
    ctx.stroke();

    // Color targets (75% and 100%)
    const targets = [
      { name: 'R', hue: 104, sat: 100 },
      { name: 'G', hue: 240, sat: 100 },
      { name: 'B', hue: 340, sat: 100 },
      { name: 'Y', hue: 167, sat: 100 },
      { name: 'C', hue: 283, sat: 100 },
      { name: 'M', hue: 61, sat: 100 }
    ];

    targets.forEach(target => {
      const angle = (target.hue - 90) * Math.PI / 180;
      const x = centerX + Math.cos(target.hue * Math.PI / 180) * radius * 0.75;
      const y = centerY + Math.sin(target.hue * Math.PI / 180) * radius * 0.75;

      ctx.fillStyle = `hsl(${target.hue}, 100%, 50%)`;
      ctx.beginPath();
      ctx.arc(x, y, 8, 0, Math.PI * 2);
      ctx.fill();

      // 75% box
      ctx.strokeStyle = 'rgba(255,255,255,0.5)';
      ctx.lineWidth = 1;
      ctx.strokeRect(x - 10, y - 10, 20, 20);
    });

    // Skin tone line
    ctx.strokeStyle = 'rgba(255, 180, 100, 0.8)';
    ctx.lineWidth = 2;
    ctx.beginPath();
    const skinAngle = 41 * Math.PI / 180;
    ctx.moveTo(centerX, centerY);
    ctx.lineTo(
      centerX + Math.cos(skinAngle) * radius,
      centerY + Math.sin(skinAngle) * radius
    );
    ctx.stroke();
  }, []);

  const drawHistogram = useCallback(() => {
    const canvas = histogramCanvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;

    // Clear
    ctx.fillStyle = '#0a0a0a';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Draw histogram (placeholder)
    ctx.strokeStyle = '#4ade80';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let x = 0; x < canvas.width; x += 2) {
      const y = Math.sin(x * 0.02 + Date.now() / 500) * 100 + Math.sin(x * 0.02) * 50;
      const yPx = canvas.height / 2 - y * 2;
      if (x === 0) {
        ctx.moveTo(x, yPx);
      } else {
        ctx.lineTo(x, yPx);
      }
    }
    ctx.stroke();

    // RGB channels
    ['#ff6b6b', '#69db7c', '#6b9fff'].forEach((color, ci) => {
      ctx.strokeStyle = color;
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (let x = 0; x < canvas.width; x += 2) {
        const y = Math.sin(x * 0.02 + ci * 2 + Date.now() / 500) * 100 + Math.sin(x * 0.02 + ci) * 50;
        const yPx = canvas.height / 2 - y * 2;
        if (x === 0) {
          ctx.moveTo(x, yPx);
        } else {
          ctx.lineTo(x, yPx);
        }
      }
      ctx.stroke();
    }
  }, []);

  const drawCIE = useCallback(() => {
    const canvas = cieCanvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;
    const centerX = width / 2;
    const centerY = height / 2;
    const radius = Math.min(width, height) / 2 - 20;

    // Clear
    ctx.fillStyle = '#0a0a0a';
    ctx.fillRect(0, 0, width, height);

    // Draw spectral locus (simplified)
    ctx.strokeStyle = 'rgba(255,255,255,0.3)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
    ctx.stroke();

    // Draw spectral locus points (simplified)
    ctx.strokeStyle = 'white';
    ctx.lineWidth = 2;
    ctx.beginPath();
    for (let i = 0; i <= 360; i += 5) {
      const angle = (i - 90) * Math.PI / 180;
      const x = centerX + Math.cos(i * Math.PI / 180) * radius;
      const y = centerY + Math.sin(i * Math.PI / 180) * radius;
      if (i === 0) {
        ctx.moveTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    }
    ctx.stroke();

    // White point
    ctx.fillStyle = 'white';
    ctx.beginPath();
    ctx.arc(centerX, centerY, 4, 0, Math.PI * 2);
    ctx.fill();

    // D65 white point label
    ctx.fillStyle = 'white';
    ctx.font = '10px monospace';
    ctx.textAlign = 'center';
    ctx.fillText('D65', centerX, centerY - 10);
  }, []);

  const scopeTabs = [
    { id: 'waveform', label: 'Waveform', icon: '📈' },
    { id: 'vectorscope', label: 'Vectorscope', icon: '🎯' },
    { id: 'histogram', label: 'Histogram', icon: '📊' },
    { id: 'cie', label: 'CIE xy', icon: '🌈' }
  ];

  return (
    <div className="scopes-panel">
      <div className="scopes-header">
        <h3>Scopes</h3>
        <div className="scopes-controls">
          <div className="scope-tabs">
            {['waveform', 'vectorscope', 'histogram', 'cie'].map(scope => (
              <button
                key={scope}
                className={`scope-tab ${activeScope === scope ? 'active' : ''}`}
                onClick={() => setActiveScope(scope as any)}
              >
                {scope.charAt(0).toUpperCase() + scope.slice(1)}
              </button>
            ))}
          </div>
          <div className="scopes-settings">
            <label>
              <input
                type="checkbox"
                checked={isPlaying}
                onChange={(e) => setIsPlaying(e.target.checked)}
              />
              Live
            </label>
            <span className="fps-counter">FPS: {frameRate}</span>
          </div>
        </div>
      </div>

      <div className="scopes-grid">
        <div className="scope-container">
          <div className="scope-header">
            <h3>Waveform</h3>
            <div className="scope-options">
              <select
                value={settings.waveform.mode}
                onChange={(e) => setSettings({ ...settings, waveform: { ...settings.waveform, mode: e.target.value } })}
              >
                <option value="luma">Luma</option>
                <option value="rgb">RGB</option>
                <option value="rgb-parade">RGB Parade</option>
              </select>
              <select
                value={settings.waveform.scale}
                onChange={(e) => setSettings({ ...settings, waveform: { ...settings.waveform, scale: e.target.value } })}
              >
                <option value="ire">IRE</option>
                <option value="digital">Digital</option>
              </select>
            </div>
          </div>
          <canvas
            ref={waveformCanvasRef}
            className="scope-canvas"
            width={600}
            height={300}
          />
        </div>

        <div className="scope-container">
          <div className="scope-header">
            <h3>Vectorscope</h3>
            <div className="scope-options">
              <select
                value={settings.vectorscope.mode}
                onChange={(e) => setSettings({ ...settings, vectorscope: { ...settings.vectorscope, mode: e.target.value } })}
              >
                <option value="75%">75%</option>
                <option value="100%">100%</option>
              </select>
              <label>
                <input
                  type="checkbox"
                  checked={settings.vectorscope.showSkinTone}
                  onChange={(e) => setSettings({ ...settings, vectorscope: { ...settings.vectorscope, showSkinTone: e.target.checked } })}
                />
                Skin Tone
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={settings.vectorscope.showAxes}
                  onChange={(e) => setSettings({ ...settings, vectorscope: { ...settings.vectorscope, showAxes: e.target.checked } })}
                />
                Axes
              </label>
            </div>
          </div>
          <canvas
            ref={vectorscopeCanvasRef}
            className="scope-canvas"
            width={300}
            height={300}
          />
        </div>

        <div className="scope-container">
          <div className="scope-header">
            <h3>Histogram</h3>
            <div className="scope-options">
              <select
                value={settings.histogram.mode}
                onChange={(e) => setSettings({ ...settings, histogram: { ...settings.histogram, mode: e.target.value } })}
              >
                <option value="rgb">RGB</option>
                <option value="luma">Luma</option>
                <option value="rgb-parade">RGB Parade</option>
              </select>
              <select
                value={settings.histogram.scale}
                onChange={(e) => setSettings({ ...settings, histogram: { ...settings.histogram, scale: e.target.value } })}
              >
                <option value="linear">Linear</option>
                <option value="log">Log</option>
              </select>
              <label>
                <input
                  type="checkbox"
                  checked={settings.histogram.normalize}
                  onChange={(e) => setSettings({ ...settings, histogram: { ...settings.histogram, normalize: e.target.checked } })}
                />
                Normalize
              </label>
            </div>
          </div>
          <canvas
            ref={histogramCanvasRef}
            className="scope-canvas"
            width={600}
            height={300}
          />
        </div>

        <div className="scope-container">
          <div className="scope-header">
            <h3>CIE xy</h3>
            <div className="scope-options">
              <select
                value={settings.cie.gamut}
                onChange={(e) => setSettings({ ...settings, cie: { ...settings.cie, gamut: e.target.value } })}
              >
                <option value="rec709">Rec.709</option>
                <option value="p3">P3</option>
                <option value="rec2020">Rec.2020</option>
              </select>
              <label>
                <input
                  type="checkbox"
                  checked={settings.cie.showWhitePoint}
                  onChange={(e) => setSettings({ ...settings, cie: { ...settings.cie, showWhitePoint: e.target.checked } })}
                />
                White Point
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={settings.cie.showPlanckian}
                  onChange={(e) => setSettings({ ...settings, cie: { ...settings.cie, showPlanckian: e.target.checked } })}
                />
                Planckian
              </label>
            </div>
          </div>
          <canvas
            ref={cieCanvasRef}
            className="scope-canvas"
            width={300}
            height={300}
          />
        </div>
      </div>
    </div>
  );
};

export default Scopes;