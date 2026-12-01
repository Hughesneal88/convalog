// Project types for LogConvert Desktop

export interface Clip {
  id: string;
  name: string;
  path: string;
  metadata: VideoMetadata;
  inPoint: number; // frame number
  outPoint: number; // frame number
  duration: number; // frames
  gradeParams?: GradeParams;
  luts?: Lut3D[];
}

export interface VideoMetadata {
  width: number;
  height: number;
  bitDepth: number;
  codec: string;
  durationSeconds: number;
  frameRate: string;
  detectedLogFormat?: string;
  colorPrimaries?: string;
  transferCharacteristic?: string;
  matrixCoefficients?: string;
}

export interface GradeParams {
  primary: PrimaryGrade;
  curves: CurveSet;
  qualifiers: Qualifier[];
  creative: CreativeGrade;
}

export interface PrimaryGrade {
  lift: [number, number, number];
  gamma: [number, number, number];
  gain: [number, number, number];
  offset: [number, number, number];
  contrast: number;
  pivot: number;
  saturation: number;
  temperature: number;
  tint: number;
}

export interface CurveSet {
  master: [number, number][];
  red: [number, number][];
  green: [number, number][];
  blue: [number, number][];
  hueVsHue: [number, number][];
  hueVsSat: [number, number][];
  lumaVsSat: [number, number][];
  satVsSat: [number, number][];
}

export interface Qualifier {
  id: string;
  hueCenter: number;
  hueWidth: number;
  saturationMin: number;
  saturationMax: number;
  lumaMin: number;
  lumaMax: number;
  softness: number;
}

export interface CreativeGrade {
  lutBlend: number;
  halation: number;
  grain: number;
  gateWeave: number;
  vignette: number;
}

export interface Lut3D {
  id: string;
  name: string;
  size: number;
  data: number[][]; // [r, g, b] for each point
  domainMin: [number, number, number];
  domainMax: [number, number, number];
  intensity: number;
  blendMode: BlendMode;
}

export type BlendMode = 'normal' | 'multiply' | 'screen' | 'overlay';

export interface ExportPreset {
  name: string;
  codec: string;
  profile: string;
  bitDepth: number;
  container: string;
  colorTags: ColorTags;
}

export interface ColorTags {
  primaries: number | null;
  transfer: number | null;
  matrix: number | null;
}

export interface ExportPresetConfig {
  name: string;
  codec: string;
  profile: string;
  bitDepth: number;
  container: string;
  colorTags: ColorTags;
}

export interface Project {
  id: string;
  name: string;
  createdAt: string;
  updatedAt: string;
  clips: Clip[];
  exportPreset: ExportPresetConfig;
  colorManagement: ColorManagement;
  settings: ProjectSettings;
}

export interface ColorManagement {
  mode: 'auto' | 'aces' | 'ocio' | 'custom';
  acesVersion?: string;
  idt?: string;
  odt?: string;
  ocioConfigPath?: string;
  customMatrix?: number[][];
  customCurve?: CurveParams;
}

export interface CurveParams {
  logFormat: string;
  coefficients?: number[];
}

export interface ProjectSettings {
  proxyResolution: number; // denominator (4 = 1/4 resolution)
  cacheDirectory: string;
  autoSave: boolean;
  autoSaveInterval: number; // seconds
}

export interface ProjectFile {
  version: string;
  project: Project;
}

// Serialization functions
export function serializeProject(project: Project): string {
  return JSON.stringify({
    version: '1.0',
    project: project
  }, null, 2);
}

export function deserializeProject(json: string): ProjectFile {
  return JSON.parse(json);
}

export function createTestProject(): Project {
  return {
    id: crypto.randomUUID(),
    name: 'Test Project',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    clips: [],
    exportPreset: {
      name: 'ProRes 422 HQ',
      codec: 'prores_ks',
      profile: 'hq',
      bitDepth: 10,
      container: 'mov',
      colorTags: { primaries: null, transfer: null, matrix: null }
    },
    colorManagement: {
      mode: 'auto'
    },
    settings: {
      proxyResolution: 4,
      cacheDirectory: '',
      autoSave: true,
      autoSaveInterval: 300
    }
  };
}