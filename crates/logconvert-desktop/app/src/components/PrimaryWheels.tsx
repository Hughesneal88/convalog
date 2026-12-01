import React, { useState, useRef, useEffect, useCallback } from 'react';
import { PrimaryGrade } from '../types/project';

interface PrimaryWheelsProps {
  grade: PrimaryGrade;
  onChange: (updates: Partial<PrimaryGrade>) => void;
}

interface WheelProps {
  label: string;
  value: [number, number];
  onChange: (value: [number, number]) => void;
  min?: number;
  max?: number;
  step?: number;
}

const Wheel: React.FC<WheelProps> = ({ label, value, onChange, min = -1, max = 1, step = 0.01 }) => {
  const [x, setX] = useState(value[0]);
  const [y, setY] = useState(value[1]);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const isDraggingRef = React.useRef(false);

  useEffect(() => {
    setX(value[0]);
    setY(value[1]);
  }, [value]);

  const handleMouseDown = (e: React.MouseEvent) => {
    e.preventDefault();
    setIsDragging(true);
    updateFromMouse(e.nativeEvent);
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (isDragging) {
      updateFromMouse(e.nativeEvent);
    }
  };

  const handleMouseUp = () => {
    setIsDragging(false);
  };

  const updateFromMouse = useCallback((e: MouseEvent) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = (e.clientX - rect.left) / rect.width;
    const y = (e.clientY - rect.top) / rect.height;

    const cx = x * 2 - 1;
    const cy = 1 - (y * 2 - 1);
    const dist = Math.sqrt(cx * cx + cy * cy);

    if (dist > 1) {
      const angle = Math.atan2(cy, cx);
      const newX = Math.cos(angle);
      const newY = Math.sin(angle);
      onChange([newX, newY]);
    } else {
      onChange([cx, cy]);
    }
  }, []);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    // Vertical scroll for Y, horizontal for X with shift
    if (e.shiftKey) {
      onChange([x + e.deltaY * 0.005, y]);
    } else {
      onChange([x, y + e.deltaY * 0.005]);
    }
  };

  const handleSliderX = (e: React.ChangeEvent<HTMLInputElement>) => {
    onChange([parseFloat(e.target.value), y]);
  };

  const handleSliderY = (e: React.ChangeEvent<HTMLInputElement>) => {
    onChange([x, parseFloat(e.target.value)]);
  };

  const cx = x;
  const cy = y;
  const angle = Math.atan2(cy, cx);
  const radius = Math.sqrt(cx * cx + cy * cy);
  const angleDeg = (angle * 180 / Math.PI + 360) % 360;

  return (
    <div className="color-wheel">
      <div className="wheel-label">{label}</div>
      <div className="wheel-container">
        <canvas
          ref={canvasRef}
          width={120}
          height={120}
          onMouseDown={handleMouseDown}
          onMouseMove={handleMouseMove}
          onMouseUp={handleMouseUp}
          onMouseLeave={handleMouseUp}
          onWheel={handleWheel}
          style={{ touchAction: 'none' }}
        />
        {isDragging && <div className="wheel-value">H: {Math.round(angleDeg)}° S: {Math.round(radius * 100)}%</div>}
      </div>
      <div className="wheel-controls">
        <div className="wheel-slider">
          <label>X</label>
          <input
            type="range"
            min="-1"
            max="1"
            step="0.01"
            value={x}
            onChange={handleSliderX}
          />
          <span className="wheel-value">{x.toFixed(2)}</span>
        </div>
        <div className="wheel-slider">
          <label>Y</label>
          <input
            type="range"
            min="-1"
            max="1"
            step="0.01"
            value={y}
            onChange={handleSliderY}
          />
          <span className="wheel-value">{y.toFixed(2)}</span>
        </div>
      </div>
    </div>
  );
};

const PrimaryWheels: React.FC<PrimaryWheelsProps> = ({ grade, onChange }) => {
  return (
    <div className="primary-wheels">
      <div className="wheels-grid">
        <Wheel
          label="Lift"
          value={grade.lift}
          onChange={(v) => onChange({ lift: v })}
        />
        <Wheel
          label="Gamma"
          value={grade.gamma}
          onChange={(v) => onChange({ gamma: v })}
        />
        <Wheel
          label="Gain"
          value={grade.gain}
          onChange={(v) => onChange({ gain: v })}
        />
        <Wheel
          label="Offset"
          value={grade.offset}
          onChange={(v) => onChange({ offset: v })}
        />
      </div>

      <div className="primary-controls">
        <div className="control-group">
          <label>
            Contrast
            <input
              type="range"
              min="0"
              max="3"
              step="0.01"
              value={grade.contrast}
              onChange={(e) => onChange({ contrast: parseFloat(e.target.value) })}
            />
            <span>{grade.contrast.toFixed(2)}</span>
          </label>
          <label>
            Pivot
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={grade.pivot}
              onChange={(e) => onChange({ pivot: parseFloat(e.target.value) })}
            />
            <span>{grade.pivot.toFixed(2)}</span>
          </label>
        </div>

        <div className="control-group">
          <label>
            Saturation
            <input
              type="range"
              min="0"
              max="3"
              step="0.01"
              value={grade.saturation}
              onChange={(e) => onChange({ saturation: parseFloat(e.target.value) })}
            />
            <span>{grade.saturation.toFixed(2)}</span>
          </label>
          <label>
            Temp
            <input
              type="range"
              min="-100"
              max="100"
              step="1"
              value={grade.temperature}
              onChange={(e) => onChange({ temperature: parseInt(e.target.value) })}
            />
            <span>{grade.temperature}</span>
          </label>
        </div>

        <div className="control-group">
          <label>
            Tint
            <input
              type="range"
              min="-100"
              max="100"
              step="1"
              value={grade.tint}
              onChange={(e) => onChange({ tint: parseInt(e.target.value) })}
            />
            <span>{grade.tint}</span>
          </label>
        </div>

        <div className="primary-presets">
          <button className="btn-secondary btn-sm" onClick={() => {
            onChange({ lift: [0,0,0], gamma: [1,1,1], gain: [1,1,1], offset: [0,0,0], contrast: 1, pivot: 0.5, saturation: 1, temperature: 0, tint: 0 });
          }}>
            Reset All
          </button>
        </div>
      </div>
    </div>
  );
}

export default PrimaryWheels;