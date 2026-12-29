<script lang="ts">
// @unocss-include
import { chooseFiles } from '@/features/asset';
import { toCommandError } from '@/shared/backend';
import { t, tDynamic } from '@/shared/i18n';
import { notices } from '@/shared/notice';
import { revision } from '@/shared/revision';
import { Button, EmptyState, ViewFrame } from '@/shared/ui';
import { previewSpreadsheet, type SheetPreview } from '../api/import-api';
import { type CharacterTable, getCharacterTable } from '../api/table-api';
import { arrange, NAME_COLUMN, type Sort } from '../state/table-model';
import ImportDialog from './import-dialog.svelte';

interface Props {
  onopen: (id: string) => void;
}

const { onopen }: Props = $props();

let picked = $state<{ path: string; sheets: SheetPreview[] } | null>(null);
let table = $state<CharacterTable | null>(null);
let filters = $state<Record<number, string>>({});
let sort = $state<Sort>({ column: NAME_COLUMN, descending: false });

$effect(() => {
  void revision.value;
  let cancelled = false;
  getCharacterTable()
    .then((found) => {
      if (!cancelled) table = found;
    })
    .catch((failure) => {
      if (!cancelled) notices.error(toCommandError(failure).message);
    });
  return () => {
    cancelled = true;
  };
});

const headers = $derived([
  { column: NAME_COLUMN, label: t('table.name') },
  ...(table?.columns ?? []).map((column, index) => ({
    column: index,
    label: column.label ?? tDynamic(`table.${column.key}`, column.key),
  })),
]);

const active = $derived(
  new Map(
    Object.entries(filters)
      .filter(([, text]) => text.trim() !== '')
      .map(([column, text]) => [Number(column), text]),
  ),
);
const rows = $derived(arrange(table?.rows ?? [], active, sort));

async function choose() {
  try {
    const [path] = await chooseFiles(t('importing.choose'));
    if (path) picked = { path, sheets: await previewSpreadsheet(path) };
  } catch (failure) {
    notices.error(toCommandError(failure).message);
  }
}

function order(column: number) {
  sort = { column, descending: sort.column === column && !sort.descending };
}
</script>

<ViewFrame icon="i-mingcute:table-2-line" title={t('table.title')} description={t('table.subtitle')} flush>
  {#snippet actions()}
    <Button variant="primary" icon="i-mingcute:upload-2-line" onclick={choose}>{t('importing.action')}</Button>
  {/snippet}

  {#snippet toolbar()}
    <span class="text-xs font-mono text-[var(--color-text-muted)] tabular-nums" aria-live="polite">
      {t('table.count', { count: rows.length })}
    </span>
    {#if active.size > 0}
      <Button size="sm" variant="ghost" onclick={() => (filters = {})}>{t('table.clear')}</Button>
    {/if}
  {/snippet}

  {#if table && table.rows.length === 0}
    <EmptyState icon="i-mingcute:table-2-line" title={t('table.emptyTitle')} description={t('table.emptyHint')} />
  {:else if table}
    <div class="h-full overflow-auto">
      <table class="border-collapse text-xs min-w-full">
        <thead class="sticky top-0 z-10 bg-[var(--color-surface-panel)]">
          <tr>
            {#each headers as header (header.column)}
              <th
                scope="col"
                
                aria-sort={sort.column === header.column ? (sort.descending ? 'descending' : 'ascending') : 'none'}
                class="text-left font-normal p-1.5 border-b border-[var(--color-border-strong)] min-w-32 align-top {header.column === NAME_COLUMN ? 'sticky left-0 bg-[var(--color-surface-panel)]' : ''}"
              >
                <button type="button" onclick={() => order(header.column)} class="flex items-center gap-1 min-h-6 text-left bg-transparent border-0 p-0 cursor-pointer font-mono uppercase tracking-wider text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)]">
                  {header.label}
                  {#if sort.column === header.column}
                    <span class="{sort.descending ? 'i-mingcute:down-line' : 'i-mingcute:up-line'} w-3 h-3"></span>
                  {/if}
                </button>
                <input
                  type="search"
                  aria-label={t('table.filterBy', { column: header.label })}
                  placeholder={t('table.filter')}
                  value={filters[header.column] ?? ''}
                  oninput={(event) => (filters[header.column] = event.currentTarget.value)}
                  class="w-full h-7 px-1.5 rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-base)] text-[var(--color-text-primary)]"
                />
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.id)}
            <tr class="border-b border-[var(--color-border-subtle)] hover:bg-[var(--color-surface-hover)]">
              <th scope="row" class="sticky left-0 bg-[var(--color-surface-base)] text-left font-medium p-1.5 whitespace-nowrap">
                <button type="button" onclick={() => onopen(row.id)} class="bg-transparent border-0 p-0 min-h-6 cursor-pointer text-[var(--color-text-primary)] hover:underline">{row.name}</button>
              </th>
              {#each row.cells as cell}
                <td class="p-1.5 max-w-64 truncate select-text" title={cell}>{cell}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</ViewFrame>

{#if picked}
  <ImportDialog path={picked.path} sheets={picked.sheets} onclose={() => (picked = null)} />
{/if}
