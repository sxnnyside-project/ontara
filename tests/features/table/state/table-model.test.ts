import { expect, test } from 'bun:test';
import { arrange, NAME_COLUMN, numberIn } from '@/features/table/state/table-model';

const row = (name: string, ...cells: string[]) => ({
  id: name,
  name,
  entity_type: 'character',
  cells,
});
const rows = [
  row('Ana', 'Demonio', '10.000'),
  row('Beto', 'Deidad', 'Indeterminada'),
  row('Carla', 'Demonio', '17'),
  row('Dani', 'Demonio', ''),
];
const names = (found: { name: string }[]) => found.map((entry) => entry.name);

test('numbers are read with the separators they were written with', () => {
  expect(numberIn('6.000.000.000')).toBe(6_000_000_000);
  expect(numberIn('58, 000, 000')).toBe(58_000_000);
  expect(numberIn('1,5')).toBe(1.5);
  expect(numberIn('Indeterminada')).toBeNull();
});

test('ages sort by value, then words, then empty cells', () => {
  const sorted = arrange(rows, new Map(), { column: 1, descending: false });
  expect(names(sorted)).toEqual(['Carla', 'Ana', 'Beto', 'Dani']);
});

test('every filter has to match, ignoring case and accents', () => {
  const found = arrange(
    rows,
    new Map([
      [0, 'DEMÓNIO'],
      [NAME_COLUMN, 'a'],
    ]),
    { column: NAME_COLUMN, descending: true },
  );
  expect(names(found)).toEqual(['Dani', 'Carla', 'Ana']);
});
