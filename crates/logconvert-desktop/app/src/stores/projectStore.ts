import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import {
  Project,
  Clip,
  ClipId,
  ExportPresetConfig,
  ColorManagement,
  ProjectSettings,
  ProjectFile,
  serializeProject,
  deserializeProject,
  createTestProject
} from '../types/project';
import { invoke } from '@tauri-apps/api/core';

interface ProjectState {
  // State
  project: Project | null;
  isLoading: boolean;
  error: string | null;
  recentProjects: string[];

  // Actions
  newProject: (name?: string) => Promise<void>;
  loadProject: (path: string) => Promise<void>;
  saveProject: (path?: string) => Promise<void>;
  saveProjectAs: (path: string) => Promise<void>;
  closeProject: () => void;
  addClip: (clip: Clip) => void;
  removeClip: (clipId: string) => void;
  updateClip: (clipId: string, updates: Partial<Clip>) => void;
  reorderClips: (clipIds: string[]) => void;
  setExportPreset: (preset: ExportPresetConfig) => void;
  setColorManagement: (colorManagement: ColorManagement) => void;
  setSettings: (settings: Partial<ProjectSettings>) => void;
  setError: (error: string | null) => void;
  addRecentProject: (path: string) => void;
  clearError: () => void;
}

export const useProjectStore = create<ProjectState>()(
  persist(
    (set, get) => ({
      // Initial state
      project: null,
      isLoading: false,
      error: null,
      recentProjects: [],

      // Actions
      newProject: async (name = 'Untitled Project') => {
        set({ isLoading: true, error: null });
        try {
          const newProject = createTestProject();
          newProject.name = name;
          newProject.id = crypto.randomUUID();
          newProject.createdAt = new Date().toISOString();
          newProject.updatedAt = new Date().toISOString();
          set({ project: newProject, isLoading: false, error: null });
        } catch (error) {
          set({ isLoading: false, error: error instanceof Error ? error.message : 'Failed to create project' });
        }
      },

      loadProject: async (path: string) => {
        set({ isLoading: true, error: null });
        try {
          const fileContent = await invoke('read_file', { path });
          const projectFile = deserializeProject(fileContent);

          // Validate project structure
          if (!projectFile.project) {
            throw new Error('Invalid project file format');
          }

          const project = projectFile.project;
          project.updatedAt = new Date().toISOString();

          set({
            project,
            isLoading: false,
            error: null
          });

          // Add to recent projects
          get().addRecentProject(path);
        } catch (error) {
          set({
            isLoading: false,
            error: error instanceof Error ? error.message : 'Failed to load project'
          });
        }
      },

      saveProject: async (path?: string) => {
        const { project } = get();
        if (!project) {
          set({ error: 'No project to save' });
          return;
        }

        set({ isLoading: true, error: null });
        try {
          const savePath = path || (await invoke('save_file_dialog', {
            filters: [{ name: 'LogConvert Project', extensions: ['logconvert'] }]
          }));

          if (!savePath) {
            set({ isLoading: false });
            return;
          }

          const projectFile: { version: string; project: any } = {
            version: '1.0',
            project: { ...get().project, updatedAt: new Date().toISOString() }
          };

          await invoke('write_file', {
            path: savePath,
            content: JSON.stringify(projectFile, null, 2)
          });

          set({ error: null });
          get().addRecentProject(savePath);
        } catch (error) {
          set({ error: error instanceof Error ? error.message : 'Failed to save project' });
        } finally {
          set({ isLoading: false });
        }
      },

      saveProjectAs: async (path: string) => {
        await get().saveProject(path);
      },

      closeProject: () => {
        set({ project: null, error: null });
      },

      addClip: (clip: Clip) => {
        const { project } = get();
        if (!project) return;

        set({
          project: {
            ...get().project!,
            clips: [...get().project!.clips, clip],
            updatedAt: new Date().toISOString()
          }
        });
      },

      removeClip: (clipId: string) => {
        set({
          project: {
            ...get().project!,
            clips: get().project!.clips.filter(clip => clip.id !== clipId),
            updatedAt: new Date().toISOString()
          }
        });
      },

      updateClip: (clipId: string, updates: Partial<Clip>) => {
        set({
          project: {
            ...get().project!,
            clips: get().project!.clips.map(clip =>
              clip.id === clipId ? { ...clip, ...updates } : clip
            ),
            updatedAt: new Date().toISOString()
          }
        });
      },

      reorderClips: (clipIds: string[]) => {
        const clipMap = new Map(get().project!.clips.map(clip => [clip.id, clip]));
        const reorderedClips = clipIds.map(id => clipMap.get(id)).filter(Boolean) as Clip[];

        set({
          project: {
            ...get().project!,
            clips: reorderedClips,
            updatedAt: new Date().toISOString()
          }
        });
      },

      setExportPreset: (preset: ExportPresetConfig) => {
        set({
          project: {
            ...get().project!,
            exportPreset: preset,
            updatedAt: new Date().toISOString()
          }
        });
      },

      setColorManagement: (colorManagement: ColorManagement) => {
        set({
          project: {
            ...get().project!,
            colorManagement,
            updatedAt: new Date().toISOString()
          }
        });
      },

      setSettings: (settings: Partial<ProjectSettings>) => {
        set({
          project: {
            ...get().project!,
            settings: { ...get().project!.settings, ...settings },
            updatedAt: new Date().toISOString()
          }
        });
      },

      setError: (error: string | null) => {
        set({ error });
      },

      addRecentProject: (path: string) => {
        set((state) => {
          const filtered = state.recentProjects.filter(p => p !== path);
          return {
            recentProjects: [path, ...filtered].slice(0, 10)
          };
        });
      },

      clearError: () => set({ error: null }),
    }),
    {
      name: 'logconvert-project',
      partialize: (state) => ({
        recentProjects: state.recentProjects,
      }),
    }
  )
);

// Helper hook for easy access
export const useProject = () => {
  const { project, isLoading, error, ...actions } = useProjectStore();
  return { project, isLoading, error, ...actions };
}