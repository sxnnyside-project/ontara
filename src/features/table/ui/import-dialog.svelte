<script lang="ts">
import { toCommandError } from '@/shared/backend';
import { t, tDynamic } from '@/shared/i18n';
import { revision } from '@/shared/revision';
import { Banner, Button, CheckField, Dialog, SelectField } from '@/shared/ui';
import {
  IMPORT_TARGETS,
  type ImportReport,
  type ImportTarget,
  importCharacters,
  type SheetPreview,
} from '../api/import-api';

interface Props {
  path: string;
  sheets: SheetPreview[];
  onclose: () => void;
}

const { path, sheets, onclose }: Props = $props();

/** A sheet can come in when one of its columns is suggested as the name. */
const usable = (entry: SheetPreview) => entry.columns.some((column) => column.target === 'name');
// svelte-ignore state_referenced_locally
let chosen = $state<string[]>(sheets.filter(usable).map((entry) => entry.name));
// svelte-ignore state_referenced_locally
if (chosen.length === 0 && sheets[0]) chosen = [sheets[0].name];
let update = $state(false);
/** What each header is, for every sheet that has it. */
let targets = $state<Record<string, ImportTarget>>({});
let busy = $state(false);
let error = $state<string | null>(null);
let report = $state<ImportReport | null>(null);

const selected = $derived(sheets.filter((entry) => chosen.includes(entry.name)));
const columns = $derived([
  ...new Map(
    selected.flatMap((entry) => entry.columns).map((column) => [column.header, column]),
  ).values(),
]);
const rows = $derived(selected.reduce((sum, entry) => sum + entry.rows, 0));
const targetOf = (column: SheetPreview['columns'][number]) =>
  targets[column.header] ?? column.target;
const named = $derived(
  selected.length > 0 &&
    selected.every((entry) => entry.columns.some((column) => targetOf(column) === 'name')),
);
const options = IMPORT_TARGETS.map((value) => ({
  value,
  label: tDynamic(`importing.target_${value}`, value),
}));

async function run() {
  if (!named) return;
  busy = true;
  error = null;
  try {
    report = await importCharacters(
      path,
      selected.map((entry) => ({
        name: entry.name,
        columns: entry.columns.map((column) => ({
          header: column.header,
          target: targetOf(column),
        })),
      })),
      update,
    );
    revision.bump();
  } catch (failure) {
    error = toCommandError(failure).message;
  } finally {
    busy = false;
  }
}
</script>

<Dialog title={t('importing.title')} description={report ? undefined : t('importing.hint')} width="lg" {onclose}>
  {#if report}
    <p role="status" class="m-0 text-sm">
      {t('importing.created', { count: report.created })} {t('importing.updated', { count: report.updated })} {t('importing.skipped', { count: report.skipped })}
    </p>
    {#if report.notes.length > 0}
      <ul class="mt-3 mb-0 p-0 list-none flex flex-col gap-1 text-xs max-h-[40vh] overflow-y-auto select-text">
        {#each report.notes as note}
          <li><strong>{note.name}</strong>: {tDynamic(`importing.note_${note.code}`, note.code)} {note.detail}</li>
        {/each}
      </ul>
    {/if}
  {:else}
    {#if sheets.length > 1}
      <fieldset class="m-0 mb-3 p-0 border-0 flex flex-wrap gap-x-4 gap-y-1">
        <legend class="text-xs text-[var(--color-text-muted)] mb-1">{t('importing.sheets')}</legend>
        {#each sheets as entry (entry.name)}
          <CheckField
            label={`${entry.name} (${entry.rows})`}
            bind:checked={() => chosen.includes(entry.name), (on) =>
              (chosen = on ? [...chosen, entry.name] : chosen.filter((name) => name !== entry.name))}
          />
        {/each}
      </fieldset>
    {/if}
    <CheckField label={t('importing.update')} bind:checked={update} />
    <div class="flex flex-col gap-2 max-h-[50vh] overflow-y-auto">
      {#each columns as column (column.header)}
        <div class="grid grid-cols-[minmax(0,1fr)_14rem] gap-3 items-end">
          <span class="text-xs text-[var(--color-text-muted)] truncate" title={column.example}>{column.example}</span>
          <SelectField
            label={column.header}
            bind:value={() => targetOf(column), (value) => (targets[column.header] = value as ImportTarget)}
            {options}
          />
        </div>
      {/each}
    </div>
    {#if !named}
      <Banner kind="warning">{t('importing.needName')}</Banner>
    {/if}
    {#if error}
      <Banner kind="error">{error}</Banner>
    {/if}
  {/if}

  {#snippet actions()}
    {#if report}
      <Button variant="primary" onclick={onclose}>{t('importing.done')}</Button>
    {:else}
      <Button variant="ghost" onclick={onclose}>{t('importing.cancel')}</Button>
      <Button variant="primary" onclick={run} disabled={busy || !named}>
        {busy ? t('importing.working') : t('importing.run', { count: rows })}
      </Button>
    {/if}
  {/snippet}
</Dialog>
