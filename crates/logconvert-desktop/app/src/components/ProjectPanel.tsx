import React, { useState } from 'react';
import { useProjectStore } from '../stores/projectStore';
import { ExportPresetConfig, ColorManagement, ProjectSettings } from '../types/project';
import { invoke } from '@tauri-apps/api/core';

export const ProjectPanel: React.FC = () => {
  const { project, newProject, loadProject, saveProject, saveProjectAs, closeProject, setExportPreset, setColorManagement, setSettings, error, setError, recentProjects, addRecentProject } = useProjectStore();
  const [showNewProject, setShowNewProject] = useState(false);
  const [newProjectName, setNewProjectName] = useState('');
  const [showSaveAs, setShowSaveAs] = useState(false);
  const [saveAsPath, setSaveAsPath] = useState('');
  const [activeTab, setActiveTab] = useState<'general' | 'color' | 'export' | 'settings'>('general');

  const handleNewProject = async () => {
    if (newProjectName.trim()) {
      await window.useProjectStore.getState().newProject(newProjectName.trim());
      setShowNewProject(false);
      setNewProjectName('');
    }
  };

  const handleSaveProject = async () => {
    try {
      await useProjectStore.getState().saveProject();
    } catch (error) {
      console.error('Failed to save project:', error);
    }
  };

  const handleSaveProjectAs = async () => {
    if (saveAsPath.trim()) {
      try {
        await useProjectStore.getState().saveProject(saveAsPath.trim());
        setShowSaveAs(false);
        setSaveAsPath('');
      } catch (error) {
        console.error('Failed to save project:', error);
      }
    }
  };

  const handleLoadProject = async (path: string) => {
    try {
      await useProjectStore.getState().loadProject(path);
    } catch (error) {
      console.error('Failed to load project:', error);
    }
  };

  const handleCloseProject = () => {
    if (window.confirm('Close current project? Unsaved changes will be lost.')) {
      useProjectStore.getState().closeProject();
    }
  };

  const handleExportPresetChange = (preset: any) => {
    // This would need to be implemented based on the available presets
    console.log('Export preset changed:', preset);
  };

  const handleColorManagementChange = (cm: any) => {
    useProjectStore.getState().setColorManagement(cm);
  };

  const handleSettingsChange = (settings: any) => {
    useProjectStore.getState().setSettings(settings);
  };

  if (!window) return null; // SSR check

  return (
    <div className="project-panel">
      <div className="project-panel-header">
        <h3>Project</h3>
        <div className="project-panel-actions">
          <button className="btn-secondary" onClick={() => setShowNewProject(true)}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="12" y1="5" x2="12" y2="19"/>
              <line x1="5" y1="12" x2="19" y2="12"/>
            </svg>
            New
          </button>
          <button className="btn-secondary" onClick={handleSaveProject} disabled={!project}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-11a2 2 0 0 1 2-2h9"/>
            </svg>
            Save
          </button>
          <button className="btn-secondary" onClick={() => setShowSaveAs(true)} disabled={!project}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
              <polyline points="14 2 14 8 20 8"/>
            </svg>
            Save As
          </button>
          <button className="btn-secondary" onClick={() => setShowLoadProject(true)} disabled={isLoading}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
              <polyline points="14 2 14 8 20 8"/>
              <line x1="16" y1="13" x2="8" y2="13"/>
              <line x1="16" y1="17" x2="8" y2="17"/>
              <polyline points="10 9 9 9 8 9"/>
            </svg>
            Load
          </button>
          <button className="btn-danger" onClick={handleCloseProject} disabled={!project}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"/>
              <line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
            Close
          </button>
        </div>
      </div>

      {showNewProject && (
        <div className="modal-overlay" onClick={() => setShowNewProject(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3>New Project</h3>
            <div className="form-group">
              <label>Project Name</label>
              <input
                type="text"
                value={newProjectName}
                onChange={(e) => setNewProjectName(e.target.value)}
                placeholder="Untitled Project"
                autoFocus
              />
            </div>
            <div className="modal-actions">
              <button className="btn-secondary" onClick={() => { setShowNewProject(false); setNewProjectName(''); }}>Cancel</button>
              <button className="btn-primary" onClick={handleNewProject}>Create</button>
            </div>
          </div>
        </div>
      )}

      {showSaveAs && (
        <div className="modal-overlay" onClick={() => { setShowSaveAs(false); setSaveAsPath(''); }}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3>Save Project As</h3>
            <div className="form-group">
              <label>Save Location</label>
              <div className="path-input">
                <input
                  type="text"
                  value={saveAsPath}
                  onChange={(e) => setSaveAsPath(e.target.value)}
                  placeholder="Select save location..."
                  readOnly
                />
                <button className="btn-secondary" onClick={async () => {
                  const path = await window.invoke('save_file_dialog', {
                    filters: [{ name: 'LogConvert Project', extensions: ['logconvert'] }]
                  });
                  if (path) setSaveAsPath(path);
                }}>
                  Browse
                </button>
              </div>
            </div>
            <div className="modal-actions">
              <button className="btn-secondary" onClick={() => { setShowSaveAs(false); setSaveAsPath(''); }}>Cancel</button>
              <button className="btn-primary" onClick={handleSaveProjectAs} disabled={!saveAsPath.trim()}>Save</button>
            </div>
          </div>
        </div>
      )}

      <div className="project-tabs">
        <button className={`tab ${activeTab === 'general' ? 'active' : ''}`} onClick={() => setActiveTab('general')}>General</button>
        <button className={`tab ${activeTab === 'color' ? 'active' : ''}`} onClick={() => setActiveTab('color')}>Color</button>
        <button className={`tab ${activeTab === 'export' ? 'active' : ''}`} onClick={() => setActiveTab('export')}>Export</button>
        <button className={`tab ${activeTab === 'settings' ? 'active' : ''}`} onClick={() => setActiveTab('settings')}>Settings</button>
      </div>

      <div className="tab-content">
        {activeTab === 'general' && project && (
          <div className="tab-pane">
            <div className="form-group">
              <label>Project Name</label>
              <input
                type="text"
                value={project.name}
                onChange={(e) => {
                  set({ project: { ...project, name: e.target.value, updatedAt: new Date().toISOString() } });
                }}
              />
            </div>
            <div className="form-group">
              <label>Project ID</label>
              <code>{project.id}</code>
            </div>
            <div className="form-group">
              <label>Created</label>
              <span>{new Date(project.createdAt).toLocaleString()}</span>
            </div>
            <div className="form-group">
              <label>Modified</label>
              <span>{new Date(project.updatedAt).toLocaleString()}</span>
            </div>
            <div className="form-group">
              <label>Clips</label>
              <span>{project.clips.length}</span>
            </div>
          </div>
        )}

        {activeTab === 'color' && project && (
          <div className="tab-pane">
            <h3>Color Management</h3>
            <div className="form-group">
              <label>Mode</label>
              <select
                value={project.colorManagement.mode}
                onChange={(e) => handleColorManagementChange({ ...project.colorManagement, mode: e.target.value as any })}
              >
                <option value="auto">Auto</option>
                <option value="aces">ACES</option>
                <option value="ocio">OCIO</option>
                <option value="custom">Custom</option>
              </select>
            </div>
            {project.colorManagement.mode === 'aces' && (
              <>
                <div className="form-group">
                  <label>ACES Version</label>
                  <select
                    value={project.colorManagement.acesVersion || '1.3'}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, acesVersion: e.target.value })}
                  >
                    <option value="1.0">ACES 1.0</option>
                    <option value="1.1">ACES 1.1</option>
                    <option value="1.2">ACES 1.2</option>
                    <option value="1.3">ACES 1.3</option>
                  </select>
                </div>
                <div className="form-group">
                  <label>IDT</label>
                  <input
                    type="text"
                    value={project.colorManagement.idt || ''}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, idt: e.target.value })}
                    placeholder="e.g., ARRI, Sony, Panasonic"
                  />
                </div>
                <div className="form-group">
                  <label>ODT</label>
                  <input
                    type="text"
                    value={project.colorManagement.odt || ''}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, odt: e.target.value })}
                    placeholder="e.g., LogC3, Rec709"
                  />
                </div>
              </>
            }
            {project.colorManagement.mode === 'ocio' && (
              <>
                <div className="form-group">
                  <label>OCIO Config Path</label>
                  <div className="path-input">
                    <input
                      type="text"
                      value={project.colorManagement.ocioConfigPath || ''}
                      onChange={(e) => handleColorManagementChange({ ...project.colorManagement, ocioConfigPath: e.target.value })}
                      readOnly
                    />
                    <button className="btn-secondary" onClick={async () => {
                      const path = await invoke('open_file_dialog', { filters: [{ name: 'OCIO Config', extensions: ['ocio'] }] });
                      if (path) handleColorManagementChange({ ...project.colorManagement, ocioConfigPath: path });
                    }}>
                      Browse
                    </button>
                  </div>
                </div>
                <div className="form-group">
                  <label>Display</label>
                  <input
                    type="text"
                    value={project.colorManagement.display || ''}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, display: e.target.value })}
                    placeholder="e.g., sRGB, P3-D65"
                  />
                </div>
                <div className="form-group">
                  <label>View</label>
                  <input
                    type="text"
                    value={project.colorManagement.view || ''}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, view: e.target.value })}
                    placeholder="e.g., ACES 1.3, Rec709"
                  />
                </div>
              </>
            }
            {project.colorManagement.mode === 'custom' && (
              <>
                <div className="form-group">
                  <label>Custom Matrix (3x3)</label>
                  <textarea
                    value={project.colorManagement.customMatrix ? JSON.stringify(project.colorManagement.customMatrix, null, 2) : ''}
                    onChange={(e) => {
                      try {
                        const matrix = JSON.parse(e.target.value);
                        handleColorManagementChange({ ...project.colorManagement, customMatrix: matrix });
                      } catch {}
                    }}
                    rows={4}
                    placeholder="[[1,0,0],[0,1,0],[0,0,1]]"
                  />
                </div>
                <div className="form-group">
                  <label>Custom Curve</label>
                  <select
                    value={project.colorManagement.customCurve?.logFormat || 'Rec709'}
                    onChange={(e) => handleColorManagementChange({ ...project.colorManagement, customCurve: { ...project.colorManagement.customCurve, logFormat: e.target.value } })}
                  >
                    <option value="Rec709">Rec709</option>
                    <option value="LogC3">LogC3</option>
                    <option value="LogC4">LogC4</option>
                    <option value="SLog3">SLog3</option>
                    <option value="VLog">VLog</option>
                    <option value="Linear">Linear</option>
                  </select>
                </div>
              </>
            }
          </div>
        )}

        {activeTab === 'export' && project && (
          <div className="tab-pane">
            <h3>Export Preset</h3>
            <div className="form-group">
              <label>Preset</label>
              <select
                value={project.exportPreset.name}
                onChange={(e) => handleExportPresetChange(e.target.value)}
              >
                <option value="ProRes 422 Proxy">ProRes 422 Proxy</option>
                <option value="ProRes 422 LT">ProRes 422 LT</option>
                <option value="ProRes 422">ProRes 422</option>
                <option value="ProRes 422 HQ">ProRes 422 HQ</option>
                <option value="ProRes 4444">ProRes 4444</option>
                <option value="ProRes 4444 XQ">ProRes 4444 XQ</option>
                <option value="H.264 High 4:2:2">H.264 High 4:2:2</option>
                <option value="HEVC Main 10">HEVC Main 10</option>
                <option value="DNxHR HQX">DNxHR HQX</option>
              </select>
            </div>
            <div className="form-row">
              <div className="form-group">
                <label>Codec</label>
                <select
                  value={project.exportPreset.codec}
                  onChange={(e) => handleExportPresetChange({ ...project.exportPreset, codec: e.target.value })}
                >
                  <option value="prores_ks">ProRes</option>
                  <option value="libx264">H.264</option>
                  <option value="libx265">HEVC</option>
                  <option value="dnxhr">DNxHR</option>
                </select>
              </div>
              <div className="form-group">
                <label>Profile</label>
                <input
                  type="text"
                  value={project.exportPreset.profile}
                  onChange={(e) => handleExportPresetChange({ ...project.exportPreset, profile: e.target.value })}
                />
              </div>
            </div>
            <div className="form-row">
              <div className="form-group">
                <label>Bit Depth</label>
                <select
                  value={project.exportPreset.bitDepth}
                  onChange={(e) => handleExportPresetChange({ ...project.exportPreset, bitDepth: parseInt(e.target.value) })}
                >
                  <option value="8">8-bit</option>
                  <option value="10">10-bit</option>
                  <option value="12">12-bit</option>
                  <option value="16">16-bit</option>
                </select>
              </div>
              <div className="form-group">
                <label>Container</label>
                <select
                  value={project.exportPreset.container}
                  onChange={(e) => handleExportPresetChange({ ...project.exportPreset, container: e.target.value })}
                >
                  <option value="mov">MOV</option>
                  <option value="mp4">MP4</option>
                  <option value="mxf">MXF</option>
                  <option value="mkv">MKV</option>
                </select>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'settings' && project && (
          <div className="tab-pane">
            <h3>Project Settings</h3>
            <div className="form-group">
              <label>Proxy Resolution</label>
              <select
                value={project.settings.proxyResolution}
                onChange={(e) => handleSettingsChange({ proxyResolution: parseInt(e.target.value) })}
              >
                <option value="2">1/2 (Half)</option>
                <option value="4">1/4 (Quarter)</option>
                <option value="8">1/8</option>
              </select>
            </div>
            <div className="form-group">
              <label>Cache Directory</label>
              <div className="path-input">
                <input
                  type="text"
                  value={project.settings.cacheDirectory}
                  onChange={(e) => handleSettingsChange({ cacheDirectory: e.target.value })}
                  readOnly
                />
                <button className="btn-secondary" onClick={async () => {
                  const path = await invoke('open_directory_dialog');
                  if (path) handleSettingsChange({ cacheDirectory: path });
                }}>
                  Browse
                </button>
              </div>
            </div>
            <div className="form-group">
              <label>Auto Save</label>
              <label className="checkbox-label">
                <input
                  type="checkbox"
                  checked={project.settings.autoSave}
                  onChange={(e) => handleSettingsChange({ autoSave: e.target.checked })}
                />
                <span>Enable auto-save</span>
              </label>
            </div>
            <div className="form-group">
              <label>Auto-save Interval (seconds)</label>
              <input
                type="number"
                value={project.settings.autoSaveInterval}
                onChange={(e) => handleSettingsChange({ autoSaveInterval: parseInt(e.target.value) || 300 })}
                min="30"
                max="3600"
              />
            </div>
          </div>
        )}
      </div>

      {error && (
        <div className="error-banner">
          <span>{error}</span>
          <button onClick={() => { useProjectStore.getState().clearError(); }}>×</button>
        </div>
      )}
    </div>
  );
}

// Need to import the hook
import { useProject } from '../stores/projectStore';

// Add missing imports at top
// import { useProjectStore } from '../stores/projectStore';
// import { invoke } from '@tauri-apps/api/core';
// import { Project, ExportPresetConfig, ColorManagement, ProjectSettings } from '../types/project';

// Mock window object for SSR
declare const window: any;

export default ProjectPanel;