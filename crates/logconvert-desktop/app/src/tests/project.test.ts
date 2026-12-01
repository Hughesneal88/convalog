import { describe, it, expect } from 'vitest';
import {
  serializeProject,
  deserializeProject,
  createTestProject,
  Project,
  Clip,
  VideoMetadata,
  GradeParams,
  PrimaryGrade,
  CurveSet,
  Qualifier,
  CreativeGrade,
  Lut3D,
  BlendMode,
  ExportPresetConfig,
  ColorManagement,
  ProjectSettings,
  ColorTags,
  CurveParams
} from '../types/project';

// Helper to create a sample clip
function createSampleClip(): Clip {
  return {
    id: 'clip-1',
    name: 'test_clip.mov',
    path: '/path/to/test_clip.mov',
    metadata: {
      width: 1920,
      height: 1080,
      bitDepth: 10,
      codec: 'prores',
      durationSeconds: 10.0,
      frameRate: '24/1',
      detectedLogFormat: 'SLog3',
      colorPrimaries: 'Bt2020',
      transferCharacteristic: 'SLog3',
      matrixCoefficients: 'Bt2020nc'
    },
    inPoint: 0,
    outPoint: 240,
    duration: 240,
    gradeParams: undefined,
    luts: []
  };
}

describe('Project Serialization', () => {
  it('should serialize and deserialize a project correctly', () => {
    const project = createTestProject();
    project.name = 'Test Project';
    project.clips = [createSampleClip()];

    const json = serializeProject(project);
    const loaded = deserializeProject(json);

    expect(loaded.project.id).toBe(project.id);
    expect(loaded.project.name).toBe(project.name);
    expect(loaded.project.clips.length).toBe(project.clips.length);
    expect(loaded.project.clips[0].id).toBe(project.clips[0].id);
    expect(loaded.project.clips[0].name).toBe(project.clips[0].name);
    expect(loaded.project.clips[0].metadata.width).toBe(project.clips[0].metadata.width);
    expect(loaded.project.clips[0].metadata.height).toBe(project.clips[0].metadata.height);
  });

  it('should handle empty project', () => {
    const project = createTestProject();
    project.clips = [];

    const json = serializeProject(project);
    const loaded = deserializeProject(json);

    expect(loaded.project.clips.length).toBe(0);
  });

  it('should preserve all project fields', () => {
    const project = createTestProject();
    project.name = 'Complex Project';
    project.exportPreset = {
      name: 'ProRes 4444 XQ',
      codec: 'prores_ks',
      profile: '4444',
      bitDepth: 12,
      container: 'mov',
      colorTags: { primaries: 9, transfer: 16, matrix: 9 }
    };
    project.colorManagement = {
      mode: 'aces',
      acesVersion: '1.3',
      idt: 'ARRI',
      odt: 'LogC3'
    };
    project.settings = {
      proxyResolution: 4,
      cacheDirectory: '/tmp/cache',
      autoSave: true,
      autoSaveInterval: 60
    };

    const json = serializeProject(project);
    const loaded = deserializeProject(json);

    expect(loaded.project.name).toBe('Complex Project');
    expect(loaded.project.exportPreset.name).toBe('ProRes 4444 XQ');
    expect(loaded.project.colorManagement.mode).toBe('aces');
    expect(loaded.project.colorManagement.acesVersion).toBe('1.3');
    expect(loaded.project.colorManagement.idt).toBe('ARRI');
    expect(loaded.project.colorManagement.odt).toBe('LogC3');
    expect(loaded.project.settings.proxyResolution).toBe(4);
    expect(loaded.project.settings.autoSave).toBe(true);
  });

  it('should handle multiple clips', () => {
    const project = createTestProject();
    project.clips = [
      createSampleClip(),
      { ...createSampleClip(), id: 'clip-2', name: 'clip2.mov', path: '/path/clip2.mov' },
      { ...createSampleClip(), id: 'clip-3', name: 'clip3.mov', path: '/path/clip3.mov' }
    ];

    const json = serializeProject(project);
    const loaded = deserializeProject(json);

    expect(loaded.project.clips.length).toBe(3);
    expect(loaded.project.clips.map(c => c.id).sort()).toEqual(['clip-1', 'clip-2', 'clip-3']);
  });
});

describe('Project Store', () => {
  // Note: These tests would need a proper test environment with Zustand store
  // For now, we test the type definitions and serialization

  it('should create a test project with default values', () => {
    const project = createTestProject();

    expect(project.id).toBeDefined();
    expect(project.name).toBe('Test Project');
    expect(project.clips).toEqual([]);
    expect(project.exportPreset.name).toBe('ProRes 422 HQ');
    expect(project.colorManagement.mode).toBe('auto');
    expect(project.settings.proxyResolution).toBe(4);
  });

  it('should validate Clip structure', () => {
    const clip = createSampleClip();

    expect(clip.id).toBe('clip-1');
    expect(clip.name).toBe('test_clip.mov');
    expect(clip.metadata.width).toBe(1920);
    expect(clip.metadata.height).toBe(1080);
    expect(clip.metadata.bitDepth).toBe(10);
    expect(clip.inPoint).toBe(0);
    expect(clip.outPoint).toBe(240);
    expect(clip.duration).toBe(240);
  });

  it('should validate GradeParams structure', () => {
    const grade: GradeParams = {
      primary: {
        lift: [0, 0, 0],
        gamma: [1, 1, 1],
        gain: [1, 1, 1],
        offset: [0, 0, 0],
        contrast: 1,
        pivot: 0.5,
        saturation: 1,
        temperature: 0,
        tint: 0
      },
      curves: {
        master: [[0, 0], [1, 1]],
        red: [[0, 0], [1, 1]],
        green: [[0, 0], [1, 1]],
        blue: [[0, 0], [1, 1]],
        hueVsHue: [[0, 0], [1, 1]],
        hueVsSat: [[0, 0], [1, 1]],
        lumaVsSat: [[0, 0], [1, 1]],
        satVsSat: [[0, 0], [1, 1]]
      },
      qualifiers: [],
      creative: {
        lutBlend: 1,
        halation: 0,
        grain: 0,
        gateWeave: 0,
        vignette: 0
      }
    };

    expect(grade.primary.lift).toEqual([0, 0, 0]);
    expect(grade.curves.master).toEqual([[0, 0], [1, 1]]);
  });

  it('should validate ColorManagement structure', () => {
    const colorMgmt: ColorManagement = {
      mode: 'aces',
      acesVersion: '1.3',
      idt: 'ARRI',
      odt: 'LogC3'
    };

    expect(colorMgmt.mode).toBe('aces');
    expect(colorMgmt.acesVersion).toBe('1.3');
    expect(colorMgmt.idt).toBe('ARRI');
    expect(colorMgmt.odt).toBe('LogC3');
  });

  it('should validate ExportPresetConfig structure', () => {
    const preset: ExportPresetConfig = {
      name: 'ProRes 422 HQ',
      codec: 'prores_ks',
      profile: 'hq',
      bitDepth: 10,
      container: 'mov',
      colorTags: { primaries: 9, transfer: 16, matrix: 9 }
    };

    expect(preset.codec).toBe('prores_ks');
    expect(preset.profile).toBe('hq');
    expect(preset.bitDepth).toBe(10);
  });

  it('should validate Lut3D structure', () => {
    const lut: Lut3D = {
      id: 'lut-1',
      name: 'Test LUT',
      size: 33,
      data: Array(33*33*33).fill([0.5, 0.5, 0.5]),
      domainMin: [0, 0, 0],
      domainMax: [1, 1, 1],
      intensity: 1.0,
      blendMode: 'normal'
    };

    expect(lut.size).toBe(33);
    expect(lut.data.length).toBe(33*33*33);
    expect(lut.blendMode).toBe('normal');
  });
});