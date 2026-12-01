import React, { useState, useCallback, useEffect } from 'react';
import { Lut3D, BlendMode } from '../types/project';
import { invoke } from '@tauri-apps/api/core';

interface LutBrowserProps {
  luts: Lut3D[];
  onChange: (luts: Lut3D[]) => void;
  selectedLutId?: string;
  onSelect?: (lutId: string) => void;
}

interface LutInfo {
  id: string;
  name: string;
  size: number;
  format: string;
  path: string;
}

const LutBrowser: React.FC = ({ luts, onChange, selectedLutId, onSelect }) => {
  const [lutsList, setLutsList] = useState<LutInfo[]>([]);
  const [selectedLut, setSelectedLut] = useState<string | null>(null);
  const [viewMode, setViewMode] = useState<'grid' | 'list'>('grid');
  const [searchQuery, setSearchQuery] = useState('');
  const [showImportDialog, setShowImportDialog] = useState(false);
  const [importProgress, setImportProgress] = useState<{ file: string; progress: number } | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  // Load LUTs from workspace
  useEffect(() => {
    loadLuts();
  }, []);

  const loadLuts = async () => {
    try {
      // In a real implementation, this would scan the LUT directory
      // For now, we'll use the provided luts
      const lutInfos = luts.map(lut => ({
        id: lut.id,
        name: lut.name,
        size: lut.size,
        format: '.cube',
        path: `internal://${lut.id}`
      }));
      setLutsList(lutInfos);
    } catch (error) {
      console.error('Failed to load LUTs:', error);
    }
  };

  const handleImportLuts = () => {
    fileInputRef.current?.click();
  };

  const handleFileSelect = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(e.target.files || []);
    if (files.length === 0) return;

    setImportProgress({ file: '', progress: 0 });

    for (let i = 0; i < files.length; i++) {
      const file = files[i];
      setImportProgress({ file: file.name, progress: (i / files.length) * 100 });

      try {
        const content = await file.arrayBuffer();
        const lut = await invoke('parse_lut', {
          data: Array.from(new Uint8Array(content)),
          filename: file.name
        });

        // Add to store
        // This would call a store action to add the LUT
        console.log('Loaded LUT:', lut.name);
      } catch (error) {
        console.error('Failed to load LUT:', file.name, error);
      }
    }

    setImportProgress(null);
    (e.target as HTMLInputElement).value = '';
  };

  const handleImportLut = async (lutInfo: LutInfo) => {
    try {
      const lut = await invoke('load_lut', { path: lutInfo.path });
      // Add to store
    } catch (error) {
      console.error('Failed to load LUT:', error);
    }
  };

  const handleRemoveLut = (id: string) => {
    if (window.confirm('Remove this LUT?')) {
      // Remove from store
      setLutsList(prev => prev.filter(lut => lut.id !== id));
    }
  };

  const handleSelect = (lutId: string) => {
    setSelectedLut(lutId);
    onSelect?.(lutId);
  };

  const filteredLuts = useMemo(() => {
    return lutsList.filter(lut =>
      lut.name.toLowerCase().includes(searchQuery.toLowerCase())
    );
  }, [lutsList, searchQuery]);

  return (
    <div className="lut-browser">
      <div className="lut-browser-header">
        <h3>LUT Browser</h3>
        <div className="lut-browser-actions">
          <div className="search-box">
            <input
              type="text"
              placeholder="Search LUTs..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search LUTs..."
            />
          </div>
          <div className="view-toggle">
            <button
              className={`view-btn ${viewMode === 'grid' ? 'active' : ''}`}
              onClick={() => setViewMode('grid')}
              title="Grid View"
            >
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <rect x="3" y="3" width="7" height="7" rx="1"/>
                <rect x="14" y="3" width="7" height="7" rx="1"/>
                <rect x="3" y="14" width="7" height="7" rx="1"/>
                <rect x="14" y="14" width="7" height="7" rx="1"/>
              </svg>
            </button>
            <button
              className={`view-btn ${viewMode === 'list' ? 'active' : ''}`}
              onClick={() => setViewMode('list')}
              title="List View"
            >
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <line x1="4" y1="6" x2="20" y2="6"/>
                <line x1="4" y1="12" x2="20" y2="12"/>
                <line x1="4" y1="18" x2="20" y2="18"/>
              </svg>
            </button>
          </div>
          <button className="btn-primary" onClick={handleImportLuts}>
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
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
            accept=".cube,.3dl,.look"
            onChange={handleFileSelect}
            className="hidden"
            id="lut-file-import"
          />
        </div>
      </div>

      {importProgress && (
        <div className="import-progress">
          <div className="import-progress-bar">
            <div
              className="import-progress-fill"
              style={{ width: `${importProgress.progress}%` }}
            />
          </div>
          <span>Importing {importProgress.file}... {Math.round(importProgress.progress)}%</span>
        </div>
      )}

      <div className={`lut-browser-content ${viewMode}`}>
        {viewMode === 'grid' ? (
          <div className="lut-grid">
            {filteredLuts.map(lut => (
              <LutThumbnail
                key={lut.id}
                lut={lut}
                isSelected={selectedLut === lut.id}
                onClick={() => handleSelect(lut.id)}
                onDoubleClick={() => handleSelect(lut.id)}
              />
            ))}
          </div>
        ) : (
          <div className="lut-list">
            <div className="lut-list-header">
              <span className="lut-list-col lut-col-name">Name</span>
              <span className="lut-list-col lut-col-size">Size</span>
              <span className="lut-list-col lut-col-format">Format</span>
              <span className="lut-list-col lut-col-actions">Actions</span>
            </div>
            {filteredLuts.map(lut => (
              <div key={lut.id} className={`lut-list-row ${selectedLut === lut.id ? 'selected' : ''}`} onClick={() => handleSelect(lut.id)}>
                <span className="lut-list-col lut-col-name">{lut.name}</span>
                <span className="lut-list-col lut-col-size">{lut.size}³</span>
                <span className="lut-list-col lut-col-format">{lut.format}</span>
                <span className="lut-list-col lut-col-actions">
                  <button className="btn-icon btn-sm" onClick={(e) => { e.stopPropagation(); handleImportLut(lut); }} title="Load LUT">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                      <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
                      <polyline points="17 8 12 16 7 8"/>
                      <line x1="12" y1="16" x2="12" y2="8"/>
                    </svg>
                  </button>
                  <button className="btn-icon btn-sm" onClick={(e) => { e.stopPropagation(); handleRemoveLut(lut.id); }} title="Remove">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                      <line x1="18" y1="6" x2="6" y2="18"/>
                      <line x1="6" y1="6" x2="18" y2="18"/>
                    </svg>
                  </button>
                </span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

// LutThumbnail component
interface LutThumbnailProps {
  lut: {
    id: string;
    name: string;
    size: number;
    format: string;
    path: string;
  };
  isSelected: boolean;
  onClick: () => void;
  onDoubleClick?: () => void;
}

const LutThumbnail: React.FC<LutThumbnailProps> = ({ lut, isSelected, onClick, onDoubleClick }) => {
  return (
    <div
      className={`lut-thumbnail ${isSelected ? 'selected' : ''}`}
      onClick={onClick}
      onDoubleClick={onDoubleClick}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData('application/lut-id', lut.id);
      }}
    >
      <div className="lut-thumbnail-preview">
        <div className="lut-thumbnail-placeholder">
          <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
            <rect x="2" y="2" width="20" height="20" rx="2" strokeWidth="1.5"/>
            <path d="M8 12l4 4 8-8"/>
          </svg>
        </div>
        <div className="lut-thumbnail-format">{lut.format}</div>
      </div>
      <div className="lut-info">
        <div className="lut-name" title={lut.name}>{lut.name}</div>
        <div className="lut-meta">{lut.size}³ • {lut.format}</div>
      </div>
    </div>
  );
}

export default LutBrowser;