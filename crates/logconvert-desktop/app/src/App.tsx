import React from 'react';
import { MediaPool } from './components/MediaPool';
import { ProjectPanel } from './components/ProjectPanel';
import { Viewer } from './components/Viewer';
import './main.css';

function App() {
  return (
    <div className="app">
      <div className="app-layout">
        <aside className="sidebar">
          <MediaPool />
        </aside>
        <div className="main-content">
          <div className="content-split">
            <Viewer />
            <ProjectPanel />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;