import React from 'react';
import { MediaPool } from './components/MediaPool';
import { ProjectPanel } from './components/ProjectPanel';
import { Viewer } from './components/Viewer';
import { GradingPanel } from './components/GradingPanel';
import { ExportQueue } from './components/ExportQueue';
import { ExportPresets } from './components/ExportPresets';
import './main.css';

function App() {
  const [activePanel, setActivePanel] = useState<'project' | 'grading' | 'export' | 'presets'>('project');

  return (
    <div className="app">
      <div className="app-layout">
        <aside className="sidebar">
          <MediaPool />
        </aside>
        <div className="main-content">
          <div className="content-split">
            <Viewer />
            <div className="right-panel">
              <div className="panel-tabs">
                <button className={`panel-tab ${activePanel === 'project' ? 'active' : ''}`} onClick={() => setActivePanel('project')}>
                  Project
                </button>
                <button className={`panel-tab ${activePanel === 'grading' ? 'active' : ''}`} onClick={() => setActivePanel('grading')}>
                  Grading
                </button>
                <button className={`panel-tab ${activePanel === 'export' ? 'active' : ''}`} onClick={() => setActivePanel('export')}>
                  Export
                </button>
                <button className={`panel-tab ${activePanel === 'presets' ? 'active' : ''}`} onClick={() => setActivePanel('presets')}>
                  Presets
                </button>
              </div>
              <div className="panel-content">
                {activePanel === 'project' && <ProjectPanel />}
                {activePanel === 'grading' && <GradingPanel />}
                {activePanel === 'export' && <ExportQueue />}
                {activePanel === 'presets' && <ExportPresets />}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;