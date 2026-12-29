import { expect, test } from 'bun:test';
import type { Relative } from '@/features/graph/api/graph-api';
import { familyLayout, fitScale, fold } from '@/features/graph/state/family-layout';

const person = (id: string, generation: number) => ({ id, name: id, generation }) as Relative;

test('older generations sit above, children under their parents, partners together', () => {
  const { cards } = familyLayout({
    members: [
      person('me', 0),
      person('cousin', 0),
      person('wife', 0),
      person('mum', 1),
      person('uncle', 1),
    ],
    parents: [
      { parent: 'mum', child: 'me', tie: 'biological' },
      { parent: 'uncle', child: 'cousin', tie: 'biological' },
    ],
    partners: [['me', 'wife']],
  });
  const at = (id: string) => cards.find((card) => card.member.id === id);

  expect(at('mum')?.y).toBeLessThan(at('me')?.y ?? 0);
  expect(
    cards.filter((card) => card.member.generation === 0).map((card) => card.member.id),
  ).toEqual(['me', 'wife', 'cousin']);
});

test('folding a branch leaves the direct line, and fitting never enlarges', () => {
  const members = [person('me', 0), { ...person('cousin', 0), kin: 'cousin' as const }];

  expect(
    fold({ members, parents: [], partners: [] }, ['cousins']).members.map((m) => m.id),
  ).toEqual(['me']);
  expect(fitScale({ width: 100, height: 100 }, { width: 900, height: 900 })).toBe(1);
  expect(fitScale({ width: 2000, height: 100 }, { width: 1000, height: 900 })).toBe(0.5);
});
