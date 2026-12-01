import React, { useState, useCallback } from 'react';
import { CreativeGrade } from '../types/project';

interface CreativePanelProps {
  creative: CreativeGrade;
  onChange: (updates: Partial<CreativeGrade>) => void;
}

const CreativePanel: React.FC = ({ creative, onChange }) => {
  return (
    <div className="creative-panel">
      <div className="creative-section">
        <h4>LUT Blend</h4>
        <div className="control-group">
          <label>
            LUT Blend
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={creative.lutBlend}
              onChange={(e) => onChange({ lutBlend: parseFloat(e.target.value) })}
            />
            <span>{(creative.lutBlend * 100).toFixed(0)}%</span>
          </label>
        </div>
      </div>

      <div className="creative-section">
        <h4>Halation</h4>
        <div className="control-group">
          <label>
            Intensity
            <input
              type="range"
              min="0"
              max="5"
              step="0.01"
              value={creative.halation}
              onChange={(e) => onChange({ halation: parseFloat(e.target.value) })}
            />
            <span>{creative.halation.toFixed(2)}</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Threshold
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0} // threshold not in CreativeGrade yet
              onChange={(e) => { /* threshold */ }}
            />
            <span>0.00</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Softness
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0}
              onChange={(e) => { /* softness */ }}
            />
            <span>0.00</span>
          </label>
        </div>
      </div>

      <div className="creative-section">
        <h4>Grain</h4>
        <div className="control-group">
          <label>
            Amount
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={creative.grain}
              onChange={(e) => onChange({ grain: parseFloat(e.target.value) })}
            />
            <span>{(creative.grain * 100).toFixed(0)}%</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Size
            <input
              type="range"
              min="0.5"
              max="3"
              step="0.1"
              value={1}
              onChange={(e) => { /* size */ }}
            />
            <span>1.0</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Roughness
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0.5}
              onChange={(e) => { /* roughness */ }}
            />
            <span>0.50</span>
          </label>
        </div>
      </div>

      <div className="creative-section">
        <h4>Gate Weave</h4>
        <div className="control-group">
          <label>
            Intensity
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={creative.gateWeave}
              onChange={(e) => onChange({ gateWeave: parseFloat(e.target.value) })}
            />
            <span>{(creative.gateWeave * 100).toFixed(0)}%</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Frequency
            <input
              type="range"
              min="0.1"
              max="5"
              step="0.1"
              value={1}
              onChange={(e) => { /* frequency */ }}
            />
            <span>1.0</span>
          </label>
        </div>
      </div>

      <div className="creative-section">
        <h4>Vignette</h4>
        <div className="control-group">
          <label>
            Amount
            <input
              type="range"
              min="-1"
              max="1"
              step="0.01"
              value={creative.vignette}
              onChange={(e) => onChange({ vignette: parseFloat(e.target.value) })}
            />
            <span>{(creative.vignette * 100).toFixed(0)}%</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Midpoint
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0.5}
              onChange={(e) => { /* midpoint */ }}
            />
            <span>0.50</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Roundness
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0}
              onChange={(e) => { /* roundness */ }}
            />
            <span>0.00</span>
          </label>
        </div>
        <div className="control-group">
          <label>
            Feather
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={0.5}
              onChange={(e) => { /* feather */ }}
            />
            <span>0.50</span>
          </label>
        </div>
      </div>
    </div>
  );
}

export default CreativePanel;