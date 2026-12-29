import type { TableRow } from '../api/table-api';

/** Column -1 is the name. */
export const NAME_COLUMN = -1;

export interface Sort {
  column: number;
  descending: boolean;
}

const cellOf = (row: TableRow, column: number) =>
  column === NAME_COLUMN ? row.name : (row.cells[column] ?? '');

const plain = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .trim();

/** The number a cell stands for, reading `10.000`, `6,000,000` and `58, 000` as written. */
export function numberIn(text: string): number | null {
  const compact = text.trim();
  if (/^-?\d{1,3}([.,]\s?\d{3})+$/.test(compact)) return Number(compact.replace(/[.,\s]/g, ''));
  return /^-?\d+([.,]\d+)?$/.test(compact) ? Number(compact.replace(',', '.')) : null;
}

/**
 * The rows that contain every filter's text in its column, ignoring case and accents, in the
 * chosen order. Numbers sort by value and come before words; empty cells are always last.
 */
export function arrange(
  rows: readonly TableRow[],
  filters: ReadonlyMap<number, string>,
  sort: Sort,
): TableRow[] {
  const wanted = [...filters].map(([column, text]) => [column, plain(text)] as const);
  const direction = sort.descending ? -1 : 1;
  return rows
    .filter((row) => wanted.every(([column, text]) => plain(cellOf(row, column)).includes(text)))
    .sort((a, b) => {
      const left = cellOf(a, sort.column);
      const right = cellOf(b, sort.column);
      if (!left || !right) return Number(!left) - Number(!right);
      const x = numberIn(left);
      const y = numberIn(right);
      if (x !== null && y !== null) return (x - y) * direction;
      if (x !== null || y !== null) return (x === null ? 1 : -1) * direction;
      return left.localeCompare(right) * direction;
    });
}
