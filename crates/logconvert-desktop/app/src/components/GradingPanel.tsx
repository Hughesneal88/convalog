import React, { useState, useCallback, useMemo } from 'react';
import { useProjectStore } from '../stores/projectStore';
import { CurveEditor } from './CurveEditor';
import { PrimaryWheels } from './PrimaryWheels';
import { QualifierPanel } from './QualifierPanel';
import { CreativePanel } from './CreativePanel';
import { LutBrowser } from './LutBrowser';
import { GradeParams, PrimaryGrade, CurveSet, Qualifier, CreativeGrade, ExportPresetConfig } from '../types/project';
import { invoke } from '@tauri-apps/api/core';

export const GradingPanel: React.FC = () => {
  const { project, grade } = useProjectStore();
  const [activeTab, setActiveTab] = useState<'primary' | 'curves' | 'qualifiers' | 'creative' | 'luts'>('primary');
  const [localGrade, setLocalGrade] = useState<GradeParams>(() => project?.grade || {
    primary: { lift: [0,0,0], gamma: [1,1,1], gain: [1,1,1], offset: [0,0,0], contrast: 1, pivot: 0.5, saturation: 1, temperature: 0, tint: 0 },
    curves: { master: [[0,0],[1,1]], red: [[0,0],[1,1]], green: [[0,0],[1,1]], blue: [[0,0],[1,1]], hueVsHue: [[0,0],[1,1]], hueVsSat: [[0,0],[1,1]], lumaVsSat: [[0,0],[1,1]], satVsSat: [[0,0],[1,1]] },
    qualifiers: [],
    creative: { lutBlend: 1, halation: 0, grain: 0, gateWeave: 0, vignette: 0 }
  });

  const updateGrade = useCallback((updates: Partial<GradeParams>) => {
    setLocalGrade(prev => ({ ...prev, ...updates }));
  }, []);

  const updatePrimary = useCallback((updates: Partial<PrimaryGrade>) => {
    setLocalGrade(prev => ({ ...prev, primary: { ...prev.primary, ...updates } }));
  }, []);

  const updateCurves = useCallback((curves: Partial<CurveSet>) => {
    setLocalGrade(prev => ({ ...prev, curves: { ...prev.curves, ...curves } }));
  }, []);

  const updateQualifiers = useCallback((qualifiers: Qualifier[]) => {
    setLocalGrade(prev => ({ ...prev, qualifiers }));
  }, []);

  const updateCreative = useCallback((updates: Partial<CreativeGrade>) => {
    setLocalGrade(prev => ({ ...prev, creative: { ...prev.creative, ...updates } }));
  }, []);

  const applyGrade = async () => {
    // Save to project store
    // This would update the project store with the new grade
  };

  const resetGrade = () => {
    setLocalGrade({
      primary: { lift: [0,0,0], gamma: [1,1,1], gain: [1,1,1], offset: [0,0,0], contrast: 1, pivot: 0.5, saturation: 1, temperature: 0, tint: 0 },
      curves: { master: [[0,0],[1,1]], red: [[0,0],[1,1]], green: [[0,0],[1,1]], blue: [[0,0],[1,1]], hueVsHue: [[0,0],[1,1]], hueVsSat: [[0,0],[1,1]], lumaVsSat: [[0,0],[1,1]], satVsSat: [[0,0],[1,1]] },
      qualifiers: [],
      creative: { lutBlend: 1, halation: 0, grain: 0, gateWeave: 0, vignette: 0 }
    });
  };

  if (!window) return null; // SSR check

  return (
    <div className="grading-panel">
      <div className="grading-panel-header">
        <h3>Grading</h3>
        <div className="grading-actions">
          <button className="btn-secondary btn-sm" onClick={resetGrade} title="Reset Grade">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M3 12a9 9 0 1 0 18 0 9 9 0 0 0-18 0"/>
              <path d="M12 6v6l4 2"/>
            </svg>
            <span>Reset</span>
          </button>
          <button className="btn-primary" onClick={applyGrade}>
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-11a2 2 0 0 1 2-2h9"/>
            </svg>
            <span>Apply</span>
          </button>
        </div>
      </div>

      <div className="grading-tabs">
        <button className={`grading-tab ${activeTab === 'primary' ? 'active' : ''}`} onClick={() => setActiveTab('primary')}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="12" cy="12" r="10"/>
            <path d="M12 6v6l4 2"/>
          </svg>
          <span>Primary</span>
        </button>
        <button className={`grading-tab ${activeTab === 'curves' ? 'active' : ''}`} onClick={() => setActiveTab('curves')}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M3 17c0-4 4-7 9-7s9 3 9 9"/>
            <path d="M9 9h.01"/>
            <path d="M15 15h.01"/>
          </svg>
          <span>Curves</span>
        </button>
        <button className={`grading-tab ${activeTab === 'qualifiers' ? 'active' : ''}`} onClick={() => setActiveTab('qualifiers')}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="12" cy="12" r="10"/>
            <path d="M12 6v6l4 2"/>
          </svg>
          <span>Qualifiers</span>
        </button>
        <button className={`grading-tab ${activeTab === 'creative' ? 'active' : ''}`} onClick={() => setActiveTab('creative')}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.34l4.88-4.67L3 9.27l6.91-1.01L12 2z"/>
          </svg>
          <span>Creative</span>
        </button>
        <button className={`grading-tab ${activeTab === 'luts' ? 'active' : ''}`} onClick={() => setActiveTab('luts')}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M12 2L2 7l10 5 10-5-10-5z"/>
            <path d="M2 17l10 5 10-5"/>
            <path d="M2 12l10 5 10-5"/>
          </svg>
          <span>LUTs</span>
        </button>
      </div>

      <div className="grading-tab-content">
        {activeTab === 'primary' && <PrimaryWheels grade={localGrade.primary} onChange={updatePrimary} />}
        {activeTab === 'curves' && <CurveEditor curves={localGrade.curves} onChange={updateCurves} />}
        {activeTab === 'qualifiers' && <QualifierPanel qualifiers={localGrade.qualifiers} onChange={updateQualifiers} />}
        {activeTab === 'creative' && <CreativePanel creative={localGrade.creative} onChange={updateCreative} />}
        {activeTab === 'luts' && <LutBrowser luts={[]} onChange={/* TODO */} />}
      </div>
    </div>
  );
}

export default GradingPanel;