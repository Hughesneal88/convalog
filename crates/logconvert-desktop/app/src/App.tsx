import React from 'react';
import { MediaPool } from './components/MediaPool';
import { ProjectPanel } from './components/ProjectPanel';
import './main.css';

function App() {
  return (
    <div className="app">
      <div className="app-layout">
        <aside className="sidebar">
          <MediaPool />
        </aside>
        <div className="main-content">
          <ProjectPanel />
        </div>
      </div>
    </div>
  );
}

export default App;