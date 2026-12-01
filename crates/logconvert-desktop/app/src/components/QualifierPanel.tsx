import React, { useState, useCallback } from 'react';
import { Qualifier, ColorTags } from '../types/project';
import { invoke } from '@tauri-apps/api/core';

interface QualifierPanelProps {
  qualifiers: Qualifier[];
  onChange: (qualifiers: Qualifier[]) => void;
}

const hueOptions = [
  { value: 0, label: 'Red', color: '#ff6b6b' },
  { value: 30, label: 'Orange', color: '#ffa500' },
  { value: 60, label: 'Yellow', color: '#ffd93d' },
  { value: 120, label: 'Green', color: '#6bcb77' },
  { value: 180, label: 'Cyan', color: '#4ecdc4' },
  { value: 210, label: 'Blue', color: '#4d96ff' },
  { value: 270, label: 'Purple', color: '#a29bfe' },
  { value: 300, label: 'Magenta', color: '#fd79a8' },
  { value: 330, label: 'Pink', color: '#fd79a8' },
];

interface QualifierPanelProps {
  qualifiers: any[];
  onChange: (qualifiers: any[]) => void;
}

const QualifierPanel: React.FC<QualifierPanelProps> = ({ qualifiers, onChange }) => {
  const [expandedQualifier, setExpandedQualifier] = useState<string | null>(null);
  const [editingQualifier, setEditingQualifier] = useState<any | null>(null);
  const [isCreating, setIsCreating] = useState(false);

  const handleAddQualifier = () => {
    const newQualifier = {
      id: crypto.randomUUID(),
      hueCenter: 0,
      hueWidth: 30,
      saturationMin: 0,
      saturationMax: 1,
      lumaMin: 0,
      lumaMax: 1,
      softness: 5
    };
    onChange([...qualifiers, newQualifier]);
    setEditingQualifier(newQualifier);
  };

  const handleDelete = (id: string) => {
    onChange(qualifiers.filter(q => q.id !== id));
  };

  const handleUpdate = (id: string, updates: any) => {
    onChange(qualifiers.map(q => q.id === id ? { ...q, ...updates } : q));
  };

  const handleHueChange = (id: string, hue: number) => {
    handleUpdate(id, { hueCenter: hue });
  };

  const handleWidthChange = (id: string, width: number) => {
    handleUpdate(id, { hueWidth: width });
  };

  const handleSaturationChange = (id: string, field: 'min' | 'max', value: number) => {
    const updates: any = {};
    updates[`saturation${field.charAt(0).toUpperCase() + field.slice(1)}`] = value;
    handleUpdate(updates);
  };

  const handleLumaChange = (id: string, field: 'min' | 'max', value: number) => {
    handleUpdate(id, { [`luma${field.charAt(0).toUpperCase() + field.slice(1)}`]: value });
  };

  const handleSoftnessChange = (id: string, value: number) => {
    handleUpdate(id, { softness: value });
  };

  const getHueColor = (hue: number) => {
    const h = hue % 360;
    return `hsl(${h}, 100%, 50%)`;
  };

  const renderHueWheel = (hue: number, onChange: (hue: number) => void, width: number = 150) => {
    return (
      <div className="hue-wheel" style={{ width }}>
        <canvas
          width={200}
          height={200}
          style={{ border: '1px solid var(--border)', borderRadius: '8px', cursor: 'crosshair' }}
          onMouseDown={(e) => {
            const rect = e.currentTarget.getBoundingClientRect();
            const x = e.nativeEvent.clientX - e.currentTarget.getBoundingClientRect().left;
            const y = e.nativeEvent.clientY - e.currentTarget.getBoundingClientRect().top;
            const centerX = e.currentTarget.width / 2;
            const centerY = e.currentTarget.height / 2;
            const dx = x - centerX;
            const dy = y - centerY;
            const angle = Math.atan2(dy, dx) * 180 / Math.PI;
            const hue = (angle + 360) % 360;
            e.currentTarget.querySelector('input')?.value = hue.toString();
          }}
          onMouseMove={(e) => {
            if (e.buttons === 1) {
              const rect = e.currentTarget.getBoundingClientRect();
              const x = e.clientX - e.currentTarget.getBoundingClientRect().left;
              const y = e.clientY - e.currentTarget.getBoundingClientRect().top;
              const centerX = e.currentTarget.width / 2;
              const centerY = e.currentTarget.height / 2;
              const dx = x - centerX;
              const dy = y - centerY;
              const angle = Math.atan2(dy, dx) * 180 / Math.PI;
              const hue = (angle + 360) % 360;
            }
          }}
        >
          <svg width="200" height="200" viewBox="0 0 200 200">
            <defs>
              <linearGradient id="hueGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                <stop offset="0%" stopColor="red" />
                <stop offset="17%" stopColor="orange" />
                <stop offset="33%" stopColor="yellow" />
                <stop offset="50%" stopColor="green" />
                <stop offset="67%" stopColor="cyan" />
                <stop offset="83%" stopColor="blue" />
                <stop offset="100%" stopColor="red" />
              </linearGradient>
            </defs>
            <circle cx="100" cy="100" r="100" fill="url(#hueGradient)" />
            <circle cx="100" cy="100" r="100" stroke="transparent" strokeWidth="2" />
            {/* Indicator */}
            <g>
              <circle
                cx={100 + Math.cos((hue * Math.PI / 180) - Math.PI / 2) * 90}
                cy={100 + Math.sin((hue * Math.PI / 180) - Math.PI / 2) * 90}
                r="8"
                fill="white"
                stroke="black"
                strokeWidth="2"
              />
            </g>
          </svg>
        </div>
      );
    }
  };

  return (
    <div className="qualifier-panel">
      <div className="qualifier-header">
        <h4>Qualifiers</h4>
        <button className="btn-secondary btn-sm" onClick={handleAddQualifier}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <line x1="12" y1="5" x2="12" y2="19"/>
            <line x1="5" y1="12" x2="19" y2="12"/>
          </svg>
          Add Qualifier
        </button>
      </div>

      {qualifiers.length === 0 ? (
        <div className="qualifier-empty">
          <p>No qualifiers added. Click "Add Qualifier" to create one.</p>
        </div>
      ) : (
        <div className="qualifier-list">
          {qualifiers.map(qualifier => (
            <div key={qualifier.id} className={`qualifier-item ${editingQualifier?.id === qualifier.id ? 'editing' : ''}`}>
              <div className="qualifier-header-row">
                <div className="qualifier-color" style={{ backgroundColor: getHueColor(qualifier.hueCenter) }} />
                <div className="qualifier-info">
                  <span className="qualifier-name">{qualifier.id.slice(0, 8)}...</span>
                  <span className="qualifier-range">Hue: {Math.round(qualifier.hueCenter)}° ±{Math.round(qualifier.hueWidth/2)}°</span>
                </div>
                <div className="qualifier-actions">
                  <button
                    className="btn-icon btn-sm"
                    onClick={() => setEditingQualifier(qualifier)}
                    title="Edit"
                  >
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                      <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-4"/>
                      <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 4 10 10a2.121 2.121 0 0 1 0 3L7 19"/>
                    </svg>
                  </button>
                  <button
                    className="btn-icon btn-sm btn-danger"
                    onClick={() => handleDelete(qualifier.id)}
                    title="Delete"
                  >
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                      <line x1="18" y1="6" x2="6" y2="18"/>
                      <line x1="6" y1="6" x2="18" y2="18"/>
                    </svg>
                  </button>
                </div>
              </div>

              {editingQualifier?.id === qualifier.id && (
                <div className="qualifier-editor">
                  <div className="qualifier-editor-section">
                    <label>Hue Center</label>
                    <div className="hue-control">
                      <input
                        type="range"
                        min="0"
                        max="360"
                        value={qualifier.hueCenter}
                        onChange={(e) => handleHueChange(qualifier.id, parseInt(e.target.value))}
                      />
                      <span>{qualifier.hueCenter}°</span>
                    </div>
                    <div className="hue-wheel-mini" style={{ background: `hsl(${qualifier.hueCenter}, 100%, 50%)` }} />
                  </div>

                  <div className="qualifier-editor-section">
                    <label>Hue Width: {qualifier.hueWidth}°</label>
                    <input
                      type="range"
                      min="1"
                      max="180"
                      value={qualifier.hueWidth}
                      onChange={(e) => handleWidthChange(qualifier.id, parseInt(e.target.value))}
                    />
                  </div>

                  <div className="qualifier-editor-section">
                    <label>Saturation Range: {qualifier.saturationMin.toFixed(2)} - {qualifier.saturationMax.toFixed(2)}</label>
                    <div className="range-inputs">
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={qualifier.saturationMin}
                        onChange={(e) => handleSaturationChange(qualifier.id, 'min', parseFloat(e.target.value))}
                      />
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={qualifier.saturationMax}
                        onChange={(e) => handleSaturationChange(qualifier.id, 'max', parseFloat(e.target.value))}
                      />
                    </div>
                  </div>

                  <div className="qualifier-editor-section">
                    <label>Luma Range: {qualifier.lumaMin.toFixed(2)} - {qualifier.lumaMax.toFixed(2)}</label>
                    <div className="range-inputs">
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={qualifier.lumaMin}
                        onChange={(e) => handleLumaChange(qualifier.id, 'min', parseFloat(e.target.value))}
                      />
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={qualifier.lumaMax}
                        onChange={(e) => handleLumaChange(qualifier.id, 'max', parseFloat(e.target.value))}
                      />
                    </div>
                  </div>

                  <div className="qualifier-editor-section">
                    <label>Softness: {qualifier.softness.toFixed(1)}</label>
                    <input
                      type="range"
                      min="0"
                      max="20"
                      step="0.1"
                      value={qualifier.softness}
                      onChange={(e) => handleSoftnessChange(qualifier.id, parseFloat(e.target.value))}
                    />
                  </div>

                  <div className="qualifier-actions">
                    <button className="btn-secondary btn-sm" onClick={() => { setEditingQualifier(null); }}>
                      Done
                    </button>
                    <button className="btn-danger btn-sm" onClick={() => handleDelete(qualifier.id)}>
                      Delete
                    </button>
                  </div>
                </div>
              )}
            </div>
          ))}
        </div>
      )}
      <button className="btn-secondary" onClick={handleAddQualifier}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
          <line x1="12" y1="5" x2="12" y2="19"/>
          <line x1="5" y1="12" x2="19" y2="12"/>
        </svg>
        Add Qualifier
      </button>
    </div>
  );
}

export default QualifierPanel;