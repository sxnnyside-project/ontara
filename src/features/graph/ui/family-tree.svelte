<script lang="ts">
// @unocss-include
import { catalog } from '@/features/catalog';
import { navigation } from '@/features/navigation';
import { toCommandError } from '@/shared/backend';
import { t } from '@/shared/i18n';
import { revision } from '@/shared/revision';
import { Banner, Button } from '@/shared/ui';
import { type FamilyTree, getFamilyTree } from '../api/graph-api';
import {
  BRANCHES,
  type Branch,
  CARD,
  familyLayout,
  fitScale,
  fold,
  MIN_SCALE,
  type Placed,
} from '../state/family-layout';
import { kinLabel } from '../state/kin-label';

interface Props {
  focus: string;
}

const { focus }: Props = $props();

let tree = $state<FamilyTree | null>(null);
let failure = $state<string | null>(null);
let pointed = $state<string | null>(null);

$effect(() => {
  void revision.value;
  const id = focus;
  let cancelled = false;
  getFamilyTree(id)
    .then((found) => {
      if (cancelled) return;
      tree = found;
      failure = null;
    })
    .catch((error) => {
      if (!cancelled) failure = toCommandError(error).message;
    });
  return () => {
    cancelled = true;
  };
});

let folded = $state<Branch[]>([]);
let scale = $state(1);
let roomWidth = $state(0);
let roomHeight = $state(0);

const branches = $derived(
  (Object.keys(BRANCHES) as Branch[]).filter((branch) =>
    tree?.members.some((member) => (BRANCHES[branch] as readonly string[]).includes(member.kin)),
  ),
);
const layout = $derived(tree ? familyLayout(fold(tree, folded)) : null);

function zoom(next: number) {
  scale = Math.min(1.5, Math.max(MIN_SCALE, next));
}
const at = $derived(new Map((layout?.cards ?? []).map((card) => [card.member.id, card])));
/** Whose lines are drawn strong: the card pointed at, or else the focus. */
const strong = $derived(pointed ?? focus);

const links = $derived(
  (tree?.parents ?? []).flatMap((link) => {
    const parent = at.get(link.parent);
    const child = at.get(link.child);
    if (!parent || !child) return [];
    const from = { x: parent.x + CARD.width / 2, y: parent.y + CARD.height };
    const to = { x: child.x + CARD.width / 2, y: child.y };
    const middle = to.y - 28;
    return [
      {
        path: `M${from.x},${from.y} V${middle} H${to.x} V${to.y}`,
        on: link.parent === strong || link.child === strong,
        adopted: link.tie !== 'biological',
        label: catalog.termLabel('family_tie_kind', link.tie),
      },
    ];
  }),
);

const bonds = $derived(
  (tree?.partners ?? []).flatMap(([first, second]) => {
    const a = at.get(first);
    const b = at.get(second);
    if (!a || !b || a.y !== b.y) return [];
    const [left, right] = a.x < b.x ? [a, b] : [b, a];
    return [{ x1: left.x + CARD.width, x2: right.x, y: left.y + CARD.height / 2 }];
  }),
);

/** Brings the focus to the middle of the screen when it changes. */
function reveal(element: HTMLElement, card: Placed) {
  if (card.member.id === focus) element.scrollIntoView({ block: 'center', inline: 'center' });
}
</script>

{#if failure}
  <div class="p-6"><Banner kind="error">{failure}</Banner></div>
{:else if layout}
  <div class="h-full flex flex-col">
    <div class="flex flex-wrap items-center gap-2 px-4 py-2 border-b border-[var(--color-border)]">
      <Button onclick={() => zoom(scale / 1.25)} title={t('family.zoomOut')}>−</Button>
      <span class="text-xs font-mono text-[var(--color-text-muted)] w-10 text-center">{Math.round(scale * 100)}%</span>
      <Button onclick={() => zoom(scale * 1.25)} title={t('family.zoomIn')}>+</Button>
      <Button onclick={() => (scale = fitScale(layout, { width: roomWidth, height: roomHeight - 48 }))}>{t('family.fit')}</Button>
      {#each branches as branch (branch)}
        <label class="flex items-center gap-1.5 text-xs cursor-pointer">
          <input
            type="checkbox"
            checked={!folded.includes(branch)}
            onchange={() => (folded = folded.includes(branch) ? folded.filter((b) => b !== branch) : [...folded, branch])}
          />
          {t(`family.${branch}`)}
        </label>
      {/each}
    </div>
    <div class="flex-1 min-h-0 overflow-auto" bind:clientWidth={roomWidth} bind:clientHeight={roomHeight}>
    {#if tree?.members.length === 1}
      <p class="m-0 p-4 text-center text-xs text-[var(--color-text-muted)]">{t('family.alone')}</p>
    {/if}
    <div class="mx-auto my-6" style="width: {layout.width * scale}px; height: {layout.height * scale}px">
    <div class="relative origin-top-left" style="width: {layout.width}px; height: {layout.height}px; transform: scale({scale})">
      <svg class="absolute inset-0 overflow-visible pointer-events-none" width={layout.width} height={layout.height} aria-hidden="true">
        {#each links as link}
          <path d={link.path} fill="none" stroke={link.on ? 'var(--color-crown-red)' : 'var(--color-border-strong)'} stroke-width={link.on ? 2 : 1} stroke-dasharray={link.adopted ? '5 4' : undefined}>
            <title>{link.label}</title>
          </path>
        {/each}
        {#each bonds as bond}
          <line x1={bond.x1} x2={bond.x2} y1={bond.y} y2={bond.y} stroke="var(--color-crown-red)" stroke-width="4" />
        {/each}
      </svg>
      {#each layout.cards as card (card.member.id)}
        <button
          type="button"
          {@attach (element) => reveal(element, card)}
          title={t('family.center', { name: card.member.name })}
          onclick={() => navigation.open(card.member.id)}
          onpointerenter={() => (pointed = card.member.id)}
          onpointerleave={() => (pointed = null)}
          onfocus={() => (pointed = card.member.id)}
          onblur={() => (pointed = null)}
          class="absolute flex flex-col justify-center gap-0.5 px-2.5 text-left rounded-lg border cursor-pointer bg-[var(--color-surface-elevated)] hover:border-[var(--color-border-focus)]
          {card.member.id === focus ? 'border-[var(--color-crown-red)] border-2' : 'border-[var(--color-border-strong)]'}"
          style="left: {card.x}px; top: {card.y}px; width: {CARD.width}px; height: {CARD.height}px"
        >
          <span class="text-[11px] font-mono uppercase tracking-wider text-[var(--color-crown-red-text)]">{kinLabel(card.member)}</span>
          <span class="text-sm font-serif truncate text-[var(--color-text-primary)]">{card.member.name}</span>
        </button>
      {/each}
    </div>
    </div>
    </div>
  </div>
{/if}
