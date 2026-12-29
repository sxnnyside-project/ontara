import type { FamilyTree, Relative } from '../api/graph-api';

export const CARD = { width: 176, height: 56 };
const GAP = 20;
const ROW = 140;

export interface Placed {
  member: Relative;
  /** Top left corner. */
  x: number;
  y: number;
}

/** Side branches that can be folded away to leave the direct line. */
export const BRANCHES = { cousins: ['uncle_aunt', 'cousin'], nieces: ['niece_nephew'] } as const;
export type Branch = keyof typeof BRANCHES;

/** The tree without the folded branches. Links to a folded relative are not drawn. */
export function fold(tree: FamilyTree, folded: Branch[]): FamilyTree {
  const hidden = new Set<string>(folded.flatMap((branch) => BRANCHES[branch]));
  return { ...tree, members: tree.members.filter((member) => !hidden.has(member.kin)) };
}

/** The zoom at which the whole tree shows, never larger than life. */
export function fitScale(
  tree: { width: number; height: number },
  room: { width: number; height: number },
): number {
  return Math.max(MIN_SCALE, Math.min(1, room.width / tree.width, room.height / tree.height));
}

export const MIN_SCALE = 0.2;

/**
 * One row per generation, the oldest on top. Within a row people sit under their parents, and
 * partners next to each other.
 */
export function familyLayout(tree: FamilyTree): { cards: Placed[]; width: number; height: number } {
  const generations = [...new Set(tree.members.map((member) => member.generation))].sort(
    (a, b) => b - a,
  );
  const rowsOf = (generation: number) =>
    tree.members.filter((member) => member.generation === generation);
  const widest = Math.max(1, ...generations.map((generation) => rowsOf(generation).length));
  const width = widest * (CARD.width + GAP) - GAP;
  const center = new Map<string, number>();
  const cards: Placed[] = [];

  generations.forEach((generation, row) => {
    const under = (member: Relative) => {
      const above = tree.parents
        .filter((link) => link.child === member.id)
        .map((link) => center.get(link.parent))
        .filter((x) => x !== undefined);
      return above.length > 0
        ? above.reduce((sum, x) => sum + x, 0) / above.length
        : Number.POSITIVE_INFINITY;
    };
    const waiting = rowsOf(generation)
      .map((member) => ({ member, under: under(member) }))
      .sort((a, b) => a.under - b.under || a.member.name.localeCompare(b.member.name))
      .map((entry) => entry.member);
    const ordered: Relative[] = [];
    while (waiting.length > 0) {
      const next = waiting.shift() as Relative;
      ordered.push(next);
      for (const [first, second] of tree.partners) {
        const other = first === next.id ? second : second === next.id ? first : null;
        const at = waiting.findIndex((member) => member.id === other);
        if (at >= 0) ordered.push(...waiting.splice(at, 1));
      }
    }
    const start = (width - (ordered.length * (CARD.width + GAP) - GAP)) / 2;
    ordered.forEach((member, index) => {
      const x = start + index * (CARD.width + GAP);
      center.set(member.id, x + CARD.width / 2);
      cards.push({ member, x, y: row * ROW });
    });
  });

  return { cards, width, height: (generations.length - 1) * ROW + CARD.height };
}
