import React, { useState, useCallback, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ExportPreset, Codec, Container, ColorTags } from '../types/export';

interface ExportPresetsProps {
  onClose?: () => void;
  onSelectPreset?: (preset: any) => void;
}

interface ExportPresetUI {
  id: string;
  name: string;
  codec: string;
  profile: string;
  bit_depth: number;
  bitrate_mbps?: number;
  color_tags: {
    primaries: number | null;
    transfer: number | null;
    matrix: number | null;
  };
  container: string;
  is_default?: boolean;
  is_custom: boolean;
}

const codecOptions = [
  { value: 'prores_ks', label: 'ProRes' },
  { value: 'libx264', label: 'H.264' },
  { value: 'libx265', label: 'HEVC' },
  { value: 'dnxhr', label: 'DNxHR' },
  { value: 'rawvideo', label: 'Raw Video' },
];

const containerOptions = [
  { value: 'mov', label: 'MOV' },
  { value: 'mp4', label: 'MP4' },
  { value: 'mxf', label: 'MXF' },
  { value: 'mkv', label: 'MKV' },
];

const bitDepthOptions = [
  { value: 8, label: '8-bit' },
  { value: 10, label: '10-bit' },
  { value: 12, label: '12-bit' },
  { value: 16, label: '16-bit' },
];

const profileOptions: Record<string, string[]> = {
  prores_ks: ['proxy', 'lt', 'standard', 'hq', '4444', '4444xq'],
  libx264: ['baseline', 'main', 'high', 'high10', 'high422', 'high444'],
  libx265: ['main', 'main10', 'main12', 'main444-8', 'main10', 'main12', 'main444-8', 'main444-10', 'main444-12'],
  libx265: ['main', 'main10', 'main12', 'main444-8', 'main444-10', 'main444-12'],
  dnxhr: ['lb', 'sq', 'hq', 'hqx', '444'],
  hevc: ['main', 'main10', 'main12', 'main444-8', 'main444-10', 'main444-12'],
};

const containerOptions = [
  { value: 'mov', label: 'MOV' },
  { value: 'mp4', label: 'MP4' },
  { value: 'mxf', label: 'MXF' },
  { value: 'mkv', label: 'MKV' },
];

const bitDepthOptions = [
  { value: 8, label: '8-bit' },
  { value: 10, label: '10-bit' },
  { value: 12, label: '12-bit' },
  { value: 16, label: '16-bit' },
];

interface ExportPresetsProps {
  onClose?: () => void;
  onSelectPreset?: (preset: any) => void;
  initialPreset?: any;
}

export const ExportPresets: React.FC<ExportPresetsProps> = ({
  onClose,
  onSelectPreset,
  initialPreset,
}) => {
  const [presets, setPresets] = useState<Array<{
    id: string;
    name: string;
    codec: string;
    profile: string;
    bit_depth: number;
    bitrate_mbps?: number;
    color_tags: {
      primaries: number | null;
      transfer: number | null;
      matrix: number | null;
    };
    container: string;
    is_default: boolean;
    is_custom: boolean;
  }>>([]);

  const [selectedPreset, setSelectedPreset] = useState<string | null>(null);
  const [showCreateDialog, setShowCreateDialog] = useState(false);
  const [editingPreset, setEditingPreset] = useState<any | null>(null);
  const [formData, setFormData] = useState({
    name: '',
    codec: 'prores_ks',
    profile: 'hq',
    bit_depth: 10,
    bitrate_mbps: '',
    container: 'mov',
    color_primaries: null,
    transfer_characteristic: null,
    matrix_coefficients: null,
  });

  useEffect(() => {
    fetchPresets();
  }, []);

  const fetchPresets = useCallback(async () => {
    try {
      const presets = await invoke<Array<{
        id: string;
        name: string;
        codec: string;
        profile: string;
        bit_depth: number;
        bitrate_mbps?: number;
        color_tags: {
          primaries: number | null;
          transfer: number | null;
          matrix: number | null;
        };
        container: string;
        is_default: boolean;
        is_custom: boolean;
      }>('get_export_presets');
      setPresets(presets);
    } catch (error) {
      console.error('Failed to fetch presets:', error);
    }
  }, []);

  const handleCreatePreset = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const presetData = {
        name: formData.name,
        codec: formData.codec,
        profile: formData.profile,
        bit_depth: formData.bit_depth,
        bitrate_mbps: formData.bitrate_mbps ? parseInt(formData.bitrate_mbps) : undefined,
        color_tags: {
          primaries: formData.color_primaries ? parseInt(formData.color_primaries) : null,
          transfer: formData.transfer_characteristic ? parseInt(formData.transfer_characteristic) : null,
          matrix_coefficients: formData.matrix_coefficients ? parseInt(formData.matrix_coefficients) : null,
        },
        container: formData.container,
      };

      await invoke('create_export_preset', { preset: presetData });
      fetchPresets();
      setShowCreateDialog(false);
      setFormData({
        name: '',
        codec: 'prores_ks',
        profile: 'hq',
        bit_depth: 10,
        bitrate_mbps: '',
        container: 'mov',
        color_primaries: null,
        transfer_characteristic: null,
        matrix_coefficients: null,
      });
    } catch (error) {
      console.error('Failed to create preset:', error);
    }
  };

  const handleEditPreset = (preset: any) => {
    setEditingPreset(preset);
    setFormData({
      name: preset.name,
      codec: preset.codec,
      profile: preset.profile,
      bit_depth: preset.bit_depth,
      bitrate_mbps: preset.bitrate_mbps?.toString() || '',
      container: preset.container,
      color_primaries: preset.color_tags?.primaries?.toString() || '',
      transfer_characteristic: preset.color_tags?.transfer?.toString() || '',
      matrix_coefficients: preset.color_tags?.matrix?.toString() || '',
    });
    setEditingPreset(preset);
  };

  const handleUpdatePreset = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const presetData = {
        name: formData.name,
        codec: formData.codec,
        profile: formData.profile,
        bit_depth: formData.bit_depth,
        bitrate_mbps: formData.bitrate_mbps ? parseInt(formData.bitrate_mbps) : undefined,
        color_tags: {
          primaries: formData.color_primaries ? parseInt(formData.color_primaries) : null,
          transfer: formData.transfer_characteristic ? parseInt(formData.transfer_characteristic) : null,
          matrix_coefficients: formData.matrix_coefficients ? parseInt(formData.matrix_coefficients) : null,
        },
        container: formData.container,
      };

      await invoke('update_export_preset', { preset_id: editingPreset!.id, preset: presetData });
      fetchPresets();
      setEditingPreset(null);
      setFormData({
        name: '',
        codec: 'prores_ks',
        profile: 'hq',
        bit_depth: 10,
        bitrate_mbps: '',
        container: 'mov',
        color_primaries: null,
        transfer_characteristic: null,
        matrix_coefficients: null,
      });
    } catch (error) {
      console.error('Failed to update preset:', error);
    }
  };

  const handleDeletePreset = async (id: string) => {
    if (!window.confirm('Are you sure you want to delete this preset?')) return;
    try {
      await invoke('delete_export_preset', { preset_id: id });
      fetchPresets();
    } catch (error) {
      console.error('Failed to delete preset:', error);
    }
  };

  const handleSelectPreset = (preset: any) => {
    setSelectedPreset(preset.id);
    onSelectPreset?.(preset);
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (editingPreset) {
      handleUpdatePreset(e);
    } else {
      handleCreatePreset(e);
    }
  };

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: name === 'bit_depth' ? parseInt(value) : value,
    }));
  };

  const handleBitrateChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setFormData(prev => ({
      ...prev,
      bitrate_mbps: e.target.value,
    }));
  };

  const handleProfileChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    setFormData(prev => ({ ...prev, profile: e.target.value }));
  };

  const handleCodecChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    const newCodec = e.target.value;
    const profiles = profileOptions[newCodec] || ['hq'];
    setFormData(prev => ({
      ...prev,
      codec: newCodec,
      profile: profiles[0],
    }));
  };

  return (
    <div className="export-presets">
      <div className="presets-header">
        <h3>Export Presets</h3>
        <button className="btn-primary" onClick={() => { setEditingPreset(null); setShowCreateDialog(true); }}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <line x1="12" y1="5" x2="12" y2="19"/>
            <line x1="5" y1="12" x2="19" y2="12"/>
          </svg>
          New Preset
        </button>
      </div>

      <div className="presets-list">
        {presets.map(preset => (
          <div
            key={preset.id}
            className={`preset-item ${selectedPreset === preset.id ? 'selected' : ''}`}
            onClick={() => handleSelectPreset(preset)}
          >
            <div className="preset-info">
              <div className="preset-header">
                <span className="preset-name">{preset.name}</span>
                <span className={`preset-badge ${preset.is_default ? 'default' : preset.is_custom ? 'custom' : ''}`}>
                  {preset.is_default ? 'Default' : preset.is_custom ? 'Custom' : 'Built-in'}
                </span>
              </div>
              <div className="preset-details">
                <span className="preset-codec">{preset.codec}</span>
                <span className="preset-divider">|</span>
                <span className="preset-profile">{preset.profile}</span>
                <span className="preset-divider">|</span>
                <span className="preset-bitdepth">{preset.bit_depth}-bit</span>
                {preset.bitrate_mbps && (
                  <span className="preset-divider">|</span>
                  <span className="preset-bitrate">{preset.bitrate_mbps} Mbps</span>
                )}
                <span className="preset-divider">|</span>
                <span className="preset-container">{preset.container.toUpperCase()}</span>
              </div>
              <div className="preset-color-tags">
                {preset.color_tags?.primaries && (
                  <span className="color-tag" title={`Primaries: ${preset.color_tags.primaries}`}>
                    P:{preset.color_tags.primaries}
                  </span>
                )}
                {preset.color_tags?.transfer && (
                  <span className="color-tag" title={`Transfer: ${preset.color_tags.transfer}`}>
                    T:{preset.color_tags.transfer}
                  </span>
                )}
                {preset.color_tags?.matrix && (
                  <span className="color-tag" title={`Matrix: ${preset.color_tags.matrix}`}>
                    M:{preset.color_tags.matrix}
                  </span>
                )}
              </div>
            </div>
            <div className="preset-actions">
              <button className="btn-icon btn-sm" onClick={(e) => { e.stopPropagation(); setEditingPreset(preset); }} title="Edit">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-4"/>
                  <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 4 10 10a2.121 2.121 0 0 1 0 3L7 19"/>
                </svg>
              </button>
              <button
                className="btn-icon btn-sm btn-danger"
                onClick={(e) => { e.stopPropagation(); handleDeletePreset(preset.id); }}
                title="Delete"
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <line x1="18" y1="6" x2="6" y2="18"/>
                  <line x1="6" y1="6" x2="18" y2="18"/>
                </svg>
              </button>
            </div>
          </div>
        ))}
      </div>

      {showCreateDialog && (
        <div className="modal-overlay" onClick={() => { setShowCreateDialog(false); setEditingPreset(null); }}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3>{editingPreset ? 'Edit Preset' : 'Create New Preset'}</h3>
            <form onSubmit={handleSubmit}>
              <div className="form-group">
                <label>Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={handleInputChange}
                  placeholder="Preset name"
                  required
                />
              </div>

              <div className="form-row">
                <div className="form-group">
                  <label>Codec</label>
                  <select
                    name="codec"
                    value={formData.codec}
                    onChange={handleCodecChange}
                  >
                    {[
                      { value: 'prores_ks', label: 'ProRes' },
                      { value: 'libx264', label: 'H.264' },
                      { value: 'libx265', label: 'HEVC' },
                      { value: 'dnxhr', label: 'DNxHR' },
                      { value: 'rawvideo', label: 'Raw Video' },
                    ].map(opt => (
                      <option key={opt.value} value={opt.value}>{opt.label}</option>
                    ))}
                  </select>
                </div>

                <div className="form-group">
                  <label>Profile</label>
                  <select
                    name="profile"
                    value={formData.profile}
                    onChange={handleProfileChange}
                  >
                    {profileOptions[formData.codec]?.map(p => (
                      <option key={p} value={p}>{p}</option>
                    ))}
                  </select>
                </div>
              </div>

              <div className="form-row">
                <div className="form-group">
                  <label>Bit Depth</label>
                  <select
                    name="bit_depth"
                    value={formData.bit_depth}
                    onChange={handleInputChange}
                  >
                    {bitDepthOptions.map(opt => (
                      <option key={opt.value} value={opt.value}>{opt.label}</option>
                    ))}
                  </select>
                </div>

                <div className="form-group">
                  <label>Bitrate (Mbps)</label>
                  <input
                    type="number"
                    name="bitrate_mbps"
                    value={formData.bitrate_mbps}
                    onChange={handleBitrateChange}
                    placeholder="Auto"
                    min="1"
                    max="5000"
                  />
                </div>
              </div>

              <div className="form-row">
                <div className="form-group">
                  <label>Container</label>
                  <select
                    name="container"
                    value={formData.container}
                    onChange={handleInputChange}
                  >
                    {containerOptions.map(opt => (
                      <option key={opt.value} value={opt.value}>{opt.label}</option>
                    ))}
                  </select>
                </div>

                <div className="form-group">
                  <label>Color Primaries</label>
                  <select
                    name="color_primaries"
                    value={formData.color_primaries || ''}
                    onChange={handleInputChange}
                  >
                    <option value="">Auto</option>
                    <option value="1">BT.709 (1)</option>
                    <option value="4">BT.470M (4)</option>
                    <option value="5">BT.470BG (5)</option>
                    <option value="6">SMPTE 170M (6)</option>
                    <option value="7">SMPTE 240M (7)</option>
                    <option value="8">Film (8)</option>
                    <option value="9">BT.2020 (9)</option>
                    <option value="10">SMPTE 428 (10)</option>
                    <option value="11">SMPTE 431 (11)</option>
                    <option value="12">SMPTE 432 (12)</option>
                    <option value="22">EBU 3213 (22)</option>
                  </select>
                </div>
              </div>

              <div className="form-row">
                <div className="form-group">
                  <label>Transfer Characteristic</label>
                  <select
                    name="transfer_characteristic"
                    value={formData.transfer_characteristic || ''}
                    onChange={handleInputChange}
                  >
                    <option value="">Auto</option>
                    <option value="1">BT.709 (1)</option>
                    <option value="4">BT.470M (4)</option>
                    <option value="5">BT.470BG (5)</option>
                    <option value="6">SMPTE 170M (6)</option>
                    <option value="7">SMPTE 240M (7)</option>
                    <option value="8">Linear (8)</option>
                    <option value="9">Log 100:1 (9)</option>
                    <option value="10">Log 316:1 (10)</option>
                    <option value="11">IEC 61966-2-4 (11)</option>
                    <option value="12">BT.1361 (12)</option>
                    <option value="13">sRGB (13)</option>
                    <option value="14">BT.2020 10-bit (14)</option>
                    <option value="15">BT.2020 12-bit (15)</option>
                    <option value="16">PQ (16)</option>
                    <option value="17">SMPTE 428 (17)</option>
                    <option value="18">HLG (18)</option>
                  </select>
                </div>

                <div className="form-group">
                  <label>Matrix Coefficients</label>
                  <select
                    name="matrix_coefficients"
                    value={formData.matrix_coefficients || ''}
                    onChange={handleInputChange}
                  >
                    <option value="">Auto</option>
                    <option value="0">RGB (0)</option>
                    <option value="1">BT.709 (1)</option>
                    <option value="4">FCC (4)</option>
                    <option value="5">BT.470BG (5)</option>
                    <option value="6">SMPTE 170M (6)</option>
                    <option value="7">SMPTE 240M (7)</option>
                    <option value="8">YCgCo (8)</option>
                    <option value="9">BT.2020 NC (9)</option>
                    <option value="10">BT.2020 C (10)</option>
                    <option value="11">SMPTE 2085 (11)</option>
                    <option value="12">Chroma-derived NC (12)</option>
                    <option value="13">Chroma-derived C (13)</option>
                    <option value="14">ICTCP (14)</option>
                  </select>
                </div>
              </div>

              <div className="form-group">
                <label>Container</label>
                <select
                  name="container"
                  value={formData.container}
                  onChange={handleInputChange}
                >
                  {containerOptions.map(opt => (
                    <option key={opt.value} value={opt.value}>{opt.label}</option>
                  ))}
                </select>
              </div>
            </div>

            <div className="modal-actions">
              <button className="btn-secondary" onClick={() => { setShowCreateDialog(false); setEditingPreset(null); setFormData(initialFormData); }}>
                Cancel
              </button>
              <button className="btn-primary" type="submit">
                {editingPreset ? 'Update' : 'Create'}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}

export default ExportPresets;