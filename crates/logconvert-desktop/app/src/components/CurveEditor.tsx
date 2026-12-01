import React, { useState, useRef, useCallback, useEffect } from 'react';
import { CurveSet } from '../types/project';

interface CurveEditorProps {
  curves: CurveSet;
  onChange: (curves: Partial<CurveSet>) => void;
}

type CurveName = 'master' | 'red' | 'green' | 'blue' | 'hueVsHue' | 'hueVsSat' | 'lumaVsSat' | 'satVsSat';

const curveLabels: Record<CurveName, string> = {
  master: 'Master',
  red: 'Red',
  green: 'Green',
  blue: 'Blue',
  hueVsHue: 'Hue vs Hue',
  hueVsSat: 'Hue vs Sat',
  lumaVsSat: 'Luma vs Sat',
  satVsSat: 'Sat vs Sat'
};

const curveColors: Record<CurveName, string> = {
  master: '#ffffff',
  red: '#ff6b6b',
  green: '#69db7c',
  blue: '#6b9fff',
  hueVsHue: '#ffd93d',
  hueVsSat: '#ff6b6b',
  lumaVsSat: '#6bcb77',
  satVsSat: '#4d96ff'
};

interface CurveEditorProps {
  curves: {
    master: [number, number][];
    red: [number, number][];
    green: [number, number][];
    blue: [number, number][];
    hueVsHue: [number, number][];
    hueVsSat: [number, number][];
    lumaVsSat: [number, number][];
    satVsSat: [number, number][];
  };
  onChange: (curves: Partial<{
    master: [number, number][];
    red: [number, number][];
    green: [number, number][];
    blue: [number, number][];
    hueVsHue: [number, number][];
    hueVsSat: [number, number][];
    lumaVsSat: [number, number][];
    satVsSat: [number, number][];
  }>) => void;
}

const CurveEditor: React.FC<CurveEditorProps> = ({ curves, onChange }) => {
  const [activeCurve, setActiveCurve] = useState<CurveName>('master');
  const [points, setPoints] = useState<[number, number][]>(curves.master);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [selectedPoint, setSelectedPoint] = useState<number | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [hoveredPoint, setHoveredPoint] = useState<number | null>(null);

  // Sync points with active curve
  useEffect(() => {
    setPoints(curves[activeCurve]);
  }, [activeCurve, curves]);

  const canvasRef = useRef<HTMLCanvasElement>(null);

  const drawCurve = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;

    // Clear
    ctx.clearRect(0, 0, width, height);

    // Draw grid
    ctx.strokeStyle = 'rgba(255,255,255,0.05)';
    ctx.lineWidth = 1;
    for (let i = 0; i <= 10; i++) {
      const x = (i / 10) * canvas.width;
      const y = (i / 10) * canvas.height;
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, canvas.height);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();
    }

    // Draw diagonal reference line
    ctx.strokeStyle = 'rgba(255,255,255,0.1)';
    ctx.setLineDash([5, 5]);
    ctx.beginPath();
    ctx.moveTo(0, canvas.height);
    ctx.lineTo(canvas.width, 0);
    ctx.stroke();
    ctx.setLineDash([]);

    // Draw curve
    const points = [...points].sort((a, b) => a[0] - b[0]);

    if (points.length >= 2) {
      // Draw curve line
      ctx.strokeStyle = curveColors[activeCurve];
      ctx.lineWidth = 2;
      ctx.lineCap = 'round';
      ctx.lineJoin = 'round';

      ctx.beginPath();
      for (let i = 0; i < points.length; i++) {
        const [x, y] = points[i];
        const xPx = x * canvas.width;
        const yPx = canvas.height - y * canvas.height;
        if (i === 0) {
          ctx.moveTo(xPx, yPx);
        } else {
          // Catmull-Rom spline
          const prev = points[Math.max(0, points.indexOf(points[i]) - 1)];
          const next = points[Math.min(points.length - 1, points.indexOf(points[i]) + 1)];
          const prevPt = points[Math.max(0, points.indexOf(points[i]) - 1)];
          const nextPt = points[Math.min(points.length - 1, points.indexOf(points[i]) + 1)];

          // Catmull-Rom spline
          const t = 0.5;
          const p0 = points[Math.max(0, points.indexOf(points[i]) - 2)] || points[0];
          const p1 = points[i];
          const p2 = points[Math.min(points.length - 1, points.indexOf(points[i]) + 1)];
          const p3 = points[Math.min(points.length - 1, points.indexOf(points[i]) + 2)] || points[points.length - 1];

          // For smooth curve, use quadratic curves between points
          if (i === 0) {
            ctx.moveTo(points[0][0] * canvas.width, canvas.height - points[0][1] * canvas.height);
          } else {
            const prevPt = points[i - 1];
            const cpX = (prev[0] + points[i][0]) / 2;
            const cpY = (prev[1] + points[i][1]) / 2;
            ctx.quadraticCurveTo(
              cpX * canvas.width,
              canvas.height - cpY * canvas.height,
              x * canvas.width,
              canvas.height - y * canvas.height
            );
          }
        }
        ctx.stroke();
      }

      // Draw points
      points.forEach((point, index) => {
        const xPx = point[0] * canvas.width;
        const yPx = canvas.height - point[1] * canvas.height;

        // Point
        ctx.fillStyle = index === selectedPoint ? '#e94560' : curveColors[activeCurve];
        ctx.beginPath();
        ctx.arc(point[0] * canvas.width, canvas.height - point[1] * canvas.height, 6, 0, Math.PI * 2);
        ctx.fill();

        // White border
        ctx.strokeStyle = 'white';
        ctx.lineWidth = 2;
        ctx.stroke();

        // Hover indicator
        if (hoveredPoint === index) {
          ctx.strokeStyle = 'white';
          ctx.lineWidth = 3;
          ctx.stroke();
        }

        // Point label
        ctx.fillStyle = 'white';
        ctx.font = '10px monospace';
        ctx.textAlign = 'center';
        ctx.fillText(
          `${(points[index][0] * 100).toFixed(0)}%`,
          point[0] * canvas.width,
          canvas.height - points[index][1] * canvas.height - 15
        );
      });

      // Draw axes
      ctx.strokeStyle = 'rgba(255,255,255,0.2)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(0, canvas.height);
      ctx.lineTo(canvas.width, 0);
      ctx.stroke();
    }, [points, activeCurve]);

  useEffect(() => {
    drawCurve();
  }, [points, activeCurve]);

  const handleMouseDown = (e: React.MouseEvent) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = (e.clientX - canvas.offsetLeft) / canvas.clientWidth;
    const y = 1 - (e.clientY - canvas.getBoundingClientRect().top) / canvas.clientHeight;

    // Check if clicking near existing point
    let closestIndex = -1;
    let minDist = 0.05;

    points.forEach((point, index) => {
      const dist = Math.sqrt(Math.pow(point[0] - x, 2) + Math.pow(point[1] - y, 2));
      if (dist < minDist) {
        minDist = dist;
        closestIndex = points.indexOf(point);
      }
    });

    if (closestIndex !== -1) {
      setSelectedPoint(closestIndex);
    } else if (e.shiftKey) {
      // Add new point
      const newPoints = [...points, [x, y]].sort((a, b) => a[0] - b[0]);
      setPoints(newPoints);
    }
  }, []);

  const handleMouseMove = (e: React.MouseEvent) => {
    const canvas = canvasRef.current;
    if (!canvas || selectedPoint === null) return;

    const rect = canvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (e.clientX - canvas.offsetLeft) / canvas.clientWidth));
    const y = 1 - (e.clientY - canvas.getBoundingClientRect().top) / canvas.clientHeight;

    setPoints(prev => {
      const newPoints = [...points];
      newPoints[selectedPoint!] = [
        Math.max(0, Math.min(1, x)),
        Math.max(0, Math.min(1, y))
      ].sort((a, b) => a[0] - b[0]);
      return newPoints;
    });
  };

  const handleMouseUp = () => {
    if (selectedPoint !== null) {
      const newPoints = [...points].sort((a, b) => a[0] - b[0]);
      onChange({ [activeCurve]: newPoints });
      setSelectedPoint(null);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Delete' && selectedPoint !== null && points.length > 2) {
      setPoints(prev => prev.filter((_, i) => i !== selectedPoint!));
      setSelectedPoint(null);
    }
  };

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [selectedPoint]);

  const handleReset = () => {
    const defaultPoints: [number, number][] = [[0, 0], [0.25, 0.25], [0.5, 0.5], [0.75, 0.75], [1, 1]];
    setPoints(defaultPoints);
    onChange({ [activeCurve]: defaultPoints });
  };

  const curveTabs: { id: CurveName; label: string }[] = [
    { id: 'master', label: 'Master' },
    { id: 'red', label: 'Red' },
    { id: 'green', label: 'Green' },
    { id: 'blue', label: 'Blue' },
    { id: 'hueVsHue', label: 'Hue vs Hue' },
    { id: 'hueVsSat', label: 'Hue vs Sat' },
    { id: 'lumaVsSat', label: 'Luma vs Sat' },
    { id: 'satVsSat', label: 'Sat vs Sat' }
  ];

  return (
    <div className="curve-editor">
      <div className="curve-tabs">
        {curveTabs.map(tab => (
          <button
            key={tab.id}
            className={`curve-tab ${activeCurve === tab.id ? 'active' : ''}`}
            onClick={() => setActiveCurve(tab.id)}
          >
            <span style={{ color: curveColors[tab.id] }}>{tab.label}</span>
          </button>
        ))}
      </div>

      <div className="curve-canvas-container">
        <canvas
          ref={canvasRef}
          width={300}
          height={300}
          onMouseDown={(e) => handleMouseDown(e as React.MouseEvent<HTMLCanvasElement>)}
          onMouseMove={handleMouseMove}
          onMouseUp={() => setSelectedPoint(null)}
          onMouseLeave={() => setSelectedPoint(null)}
          onContextMenu={e => e.preventDefault()}
        />
        <div className="curve-info">
          {selectedPoint !== null && points[selectedPoint] && (
            <div className="point-info">
              Point {selectedPoint + 1}: X={points[selectedPoint][0].toFixed(3)}, Y={points[selectedPoint][1].toFixed(3)}
              <button className="btn-icon btn-sm" onClick={() => {
                const newPoints = points.filter((_, i) => i !== selectedPoint);
                if (newPoints.length >= 2) {
                  setPoints(newPoints);
                  onChange({ [activeCurve]: newPoints });
                }
                setSelectedPoint(null);
              }}>
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <line x1="18" y1="6" x2="6" y2="18"/>
                  <line x1="6" y1="6" x2="18" y2="18"/>
                </svg>
              </button>
            </div>
          )}
        </div>
      </div>

      <div className="curve-controls">
        <button className="btn-secondary btn-sm" onClick={handleReset}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M3 12a9 9 0 1 0 18 0 9 9 0 0 0-18 0"/>
            <path d="M12 6v6l4 2"/>
          </svg>
          Reset
        </button>
        <button className="btn-secondary" onClick={() => {
          // Copy curve
          navigator.clipboard.writeText(JSON.stringify(points));
        }}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2"/>
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
          </svg>
          Copy
        </button>
        <button className="btn-secondary" onClick={() => {
          // Paste curve
        }}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2"/>
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
          </svg>
          Paste
        </button>
      </div>
    </div>
  );
};

export default CurveEditor;