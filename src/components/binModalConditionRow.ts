import type { SmartBinFeatures, SmartConditionRow, SmartConditionTarget } from './binModalModel';
import { STRUCTURAL_CLIP_TYPES } from './binModalModel';

export function newSmartCondition(
  features: SmartBinFeatures,
  fileFormats: string[],
  installedApps: string[],
  contentTypes: Array<{ id: string; isArchived: boolean }>,
): SmartConditionRow {
  const target: SmartConditionTarget = features.clipTypes ? 'clip_type'
    : features.types ? 'content_type'
    : features.fileFormats ? 'file_format'
    : features.sources ? 'source' : 'contains';
  const value = target === 'clip_type' ? 'text'
    : target === 'file_format' ? fileFormats[0] || ''
    : target === 'source' ? installedApps[0] || 'Safari'
    : target === 'content_type'
      ? contentTypes.find((type) => !type.isArchived && !STRUCTURAL_CLIP_TYPES.has(type.id))?.id || ''
      : '';
  return { id: String(Date.now() + Math.random()), target, operator: 'is', value };
}
