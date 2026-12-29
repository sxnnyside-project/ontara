import { call } from '@/shared/backend';

/** Mirrors `ImportTarget` in `ontara-core`. */
export const IMPORT_TARGETS = [
  'ignore',
  'name',
  'summary',
  'description',
  'species',
  'gender',
  'occupation',
  'birthplace',
  'region',
  'parent',
  'faction',
  'ability',
  'ability_detail',
  'weakness',
  'tag',
  'property',
] as const;

export type ImportTarget = (typeof IMPORT_TARGETS)[number];

/** Mirrors `SheetPreview` in `src-tauri/src/import.rs`. */
export interface SheetPreview {
  name: string;
  rows: number;
  columns: { header: string; target: ImportTarget; example: string }[];
}

/** Mirrors `ImportReport` in `ontara-core`. */
export interface ImportReport {
  created: number;
  updated: number;
  skipped: number;
  notes: {
    code: 'already_exists' | 'parent_created' | 'parent_added' | 'rejected';
    name: string;
    detail: string;
  }[];
}

export function previewSpreadsheet(path: string): Promise<SheetPreview[]> {
  return call('preview_spreadsheet', { path });
}

/** Mirrors `SheetChoice` in `src-tauri/src/import.rs`. */
export interface SheetChoice {
  name: string;
  columns: { header: string; target: ImportTarget }[];
}

export function importCharacters(
  path: string,
  sheets: SheetChoice[],
  update: boolean,
): Promise<ImportReport> {
  return call('import_characters', { path, sheets, update });
}
