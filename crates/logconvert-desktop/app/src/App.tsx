import React from 'react';
import { invoke } from '@tauri-apps/api/core';

interface VideoMetadata {
  width: number;
  height: number;
  bit_depth: number;
  codec: string;
  duration_seconds: number;
  frame_rate: string;
  detected_log_format?: string;
  color_primaries?: string;
  transfer_characteristic?: string;
  matrix_coefficients?: string;
}

function App() {
  const [inputPath, setInputPath] = React.useState<string>('');
  const [targetLog, setTargetLog] = React.useState<string>('LogC3');
  const [outputPath, setOutputPath] = React.useState<string>('');
  const [metadata, setMetadata] = React.useState<VideoMetadata | null>(null);
  const [isProcessing, setIsProcessing] = React.useState(false);
  const [result, setResult] = React.useState<string | null>(null);

  const logFormats = [
    'Rec709', 'LogC3', 'LogC4', 'SLog2', 'SLog3', 'VLog', 'VLogL',
    'CanonLog', 'CLog2', 'CLog3', 'RedLog3G10', 'AppleLog', 'Linear'
  ];

  const handleProbe = async () => {
    if (!inputPath) return;
    try {
      const metadata = await invoke('probe_video', { path: inputPath });
      setMetadata(metadata);
      setResult(`Probed: ${metadata.width}x${metadata.height}, ${metadata.codec}, ${metadata.detected_log_format || 'Unknown'}`);
    } catch (error) {
      setResult(`Error: ${error}`);
    }
  };

  const handleConvert = async () => {
    if (!inputPath || !outputPath) return;
    setIsProcessing(true);
    setResult(null);
    try {
      const pipeline = {
        input: { File: inputPath },
        target_log: targetLog,
        color_config: { Custom: { matrix: [[1,0,0],[0,1,0],[0,0,1]], curve: { log_format: targetLog, coefficients: null } } },
        luts: [],
        grade: {
          primary: { lift: [0,0,0], gamma: [1,1,1], gain: [1,1,1], offset: [0,0,0], contrast: 1, pivot: 0.5, saturation: 1, temperature: 0, tint: 0 },
          curves: { master: [[0,0],[1,1]], red: [[0,0],[1,1]], green: [[0,0],[1,1]], blue: [[0,0],[1,1]], hue_vs_hue: [[0,0],[1,1]], hue_vs_sat: [[0,0],[1,1]], luma_vs_sat: [[0,0],[1,1]], sat_vs_sat: [[0,0],[1,1]] },
          qualifiers: [],
          creative: { lut_blend: 1, halation: 0, grain: 0, gate_weave: 0, vignette: 0 }
        },
        luts: [],
        grade: {
          primary: { lift: [0,0,0], gamma: [1,1,1], gain: [1,1,1], offset: [0,0,0], contrast: 1, pivot: 0.5, saturation: 1, temperature: 0, tint: 0 },
          curves: { master: [[0,0],[1,1]], red: [[0,0],[1,1]], green: [[0,0],[1,1]], blue: [[0,0],[1,1]], hue_vs_hue: [[0,0],[1,1]], hue_vs_sat: [[0,0],[1,1]], luma_vs_sat: [[0,0],[1,1]], sat_vs_sat: [[0,0],[1,1]] },
          qualifiers: [],
          creative: { lut_blend: 1, halation: 0, grain: 0, gate_weave: 0, vignette: 0 }
        },
        output: {
          codec: 'ProRes422',
          profile: 'hq',
          bit_depth: 10,
          color_tags: { primaries: null, transfer: null, matrix: null },
          container: 'Mov',
          output_path: outputPath,
          preserve_metadata: true,
          overwrite: false
        }
      };
      const result = await invoke('convert_video', { pipeline });
      setResult(`Success! Output: ${result.path} (${result.frames_processed} frames)`);
    } catch (error) {
      setResult(`Error: ${error}`);
    } finally {
      setIsProcessing(false);
    }
  };

  return (
    <div className="app">
      <header>
        <h1>LogConvert</h1>
        <p>Professional Video Log Conversion & Color Grading</p>
      </header>
      <main>
        <section className="panel">
          <h2>Video Probe</h2>
          <div className="input-group">
            <label>Input File:</label>
            <input
              type="text"
              value={inputPath}
              onChange={(e) => setInputPath(e.target.value)}
              placeholder="Path to input video file"
            />
            <button onClick={handleProbe} disabled={!inputPath || isProcessing}>
              Probe Video
            </button>
          </div>
          {metadata && (
            <div className="metadata">
              <h3>Video Metadata</h3>
              <div className="metadata-grid">
                <div><strong>Resolution:</strong> {metadata.width}x{metadata.height}</div>
                <div><strong>Bit Depth:</strong> {metadata.bit_depth}</div>
                <div><strong>Codec:</strong> {metadata.codec}</div>
                <div><strong>Duration:</strong> {metadata.duration_seconds.toFixed(2)}s</div>
                <div><strong>Frame Rate:</strong> {metadata.frame_rate}</div>
                <div><strong>Detected Log:</strong> {metadata.detected_log_format || 'Unknown'}</div>
                <div><strong>Color Primaries:</strong> {metadata.color_primaries || 'N/A'}</div>
                <div><strong>Transfer:</strong> {metadata.transfer_characteristic || 'N/A'}</div>
                <div><strong>Matrix:</strong> {metadata.matrix_coefficients || 'N/A'}</div>
              </div>
            </div>
          )}
        </section>

        <section className="panel">
          <h2>Convert Video</h2>
          <div className="input-group">
            <label>Input File:</label>
            <input
              type="text"
              value={inputPath}
              onChange={(e) => setInputPath(e.target.value)}
              placeholder="Path to input video file"
            />
          </div>
          <div className="input-group">
            <label>Output File:</label>
            <input
              type="text"
              value={outputPath}
              onChange={(e) => setOutputPath(e.target.value)}
              placeholder="Path for output video file"
            />
          </div>
          <div className="input-group">
            <label>Target Log Format:</label>
            <select value={targetLog} onChange={(e) => setTargetLog(e.target.value)}>
              {logFormats.map(fmt => (
                <option key={fmt} value={fmt}>{fmt}</option>
              ))}
            </select>
          </div>
          <button onClick={handleConvert} disabled={!inputPath || !outputPath || isProcessing}>
            {isProcessing ? 'Converting...' : 'Convert'}
          </button>
        </section>

        {result && <div className={`result ${isProcessing ? 'processing' : ''}`}>{result}</div>}
      </main>
    </div>
  );
}

export default App;