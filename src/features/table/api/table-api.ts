import { call } from '@/shared/backend';
import type { EntityId, TypeKey } from '@/shared/model';

export interface TableColumn {
  key: string;
  /** Set for properties; fixed columns are worded by the interface. */
  label: string | null;
}

export interface TableRow {
  id: EntityId;
  name: string;
  entity_type: TypeKey;
  cells: string[];
}

/** Mirrors `CharacterTable` in `src-tauri/src/table.rs`. */
export interface CharacterTable {
  columns: TableColumn[];
  rows: TableRow[];
}

export function getCharacterTable(): Promise<CharacterTable> {
  return call('get_character_table');
}
