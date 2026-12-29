<script lang="ts">
// @unocss-include
import {
  AssetPreview,
  type AttachmentView,
  attachAsset,
  chooseFiles,
  FULLART,
  findFullart,
  importAsset,
  listAttachments,
} from '@/features/asset';
import { catalog } from '@/features/catalog';
import { type Dossier, getDossier } from '@/features/dossier';
import type { EntityDetail } from '@/features/entity';
import { byKin, getFamilyTree, graphMode, type Relative } from '@/features/graph';
import {
  describeKin,
  getConnections,
  isKin,
  type KinConnection,
  navigation,
} from '@/features/navigation';
import { toCommandError } from '@/shared/backend';
import { t, tDynamic } from '@/shared/i18n';
import { describeMoment, type Instant, type PropertyContent } from '@/shared/model';
import { notices } from '@/shared/notice';
import { definitionLabel } from '@/shared/properties';
import { revision } from '@/shared/revision';
import { Button } from '@/shared/ui';

interface Props {
  detail: EntityDetail;
  onopen: (id: string) => void;
}

const { detail, onopen }: Props = $props();

let dossier = $state<Dossier | null>(null);
let kin = $state<KinConnection[]>([]);
let family = $state<Relative[]>([]);
let attachments = $state<AttachmentView[]>([]);

$effect(() => {
  void revision.value;
  const id = detail.entity.id;
  let cancelled = false;
  Promise.all([getDossier(id), getConnections(id), listAttachments(id), getFamilyTree(id)])
    .then(([found, connections, files, tree]) => {
      if (cancelled) return;
      dossier = found;
      // Family comes from the tree, which says what each one is; factions stay as connections.
      kin = connections
        .filter(isKin)
        .filter((item) => item.via === 'member_of' || item.via === 'has_member');
      family = tree.members
        .filter((member) => member.kin !== 'focus')
        .sort((a, b) => b.generation - a.generation);
      attachments = files;
    })
    .catch((failure) => {
      if (!cancelled) notices.error(toCommandError(failure).message);
    });
  return () => {
    cancelled = true;
  };
});

const art = $derived(findFullart(attachments));

interface Fact {
  label: string;
  value: string;
  link?: string | undefined;
}

function show(content: PropertyContent, definition: string): string {
  switch (content.type) {
    case 'date':
      return describeMoment(content.value);
    case 'boolean':
      return content.value ? t('entity.yes') : t('entity.no');
    case 'choice': {
      const type = detail.definitions.find((entry) => entry.id === definition)?.data_type;
      const option = type?.type === 'choice' && type.options.find((o) => o.key === content.value);
      return option ? option.label : content.value;
    }
    case 'entity_reference':
      return dossier?.entities[content.value]?.name ?? content.value;
    default:
      return String(content.value);
  }
}

const records = (key: string) =>
  dossier?.sections.find((section) => section.key === key)?.records ?? [];

const facts = $derived.by<Fact[]>(() => {
  const found: Fact[] = [];
  const profile = records('being_profile')[0] ?? {};
  for (const name of ['species', 'gender', 'birth', 'death', 'birthplace', 'occupation'] as const) {
    const value = profile[name];
    if (!value) continue;
    const label = tDynamic(`dossierFields.${name}`, name);
    if (name === 'species' || name === 'birthplace') {
      const id = value as string;
      found.push({ label, value: dossier?.entities[id]?.name ?? id, link: id });
    } else if (name === 'birth' || name === 'death') {
      found.push({ label, value: describeMoment(value as Instant) });
    } else {
      found.push({ label, value: String(value) });
    }
  }
  for (const definition of detail.definitions) {
    const values = detail.values.filter((value) => value.definition === definition.id);
    if (values.length === 0) continue;
    found.push({
      label: definitionLabel(definition),
      value: values.map((value) => show(value.content, definition.id)).join(', '),
    });
  }
  return found;
});

const traits = $derived(
  records('being_trait').map((record) => ({
    kind: catalog.termLabel('trait_kind', String(record.kind)),
    text: String(record.text),
  })),
);

async function addArt() {
  try {
    const [path] = await chooseFiles(t('entity.chooseFullart'));
    if (!path) return;
    const imported = await importAsset(path, null);
    await attachAsset({
      owner: detail.entity.id,
      asset: imported.entity.id,
      purpose: FULLART,
      note: null,
    });
    revision.bump();
  } catch (failure) {
    notices.error(toCommandError(failure).message);
  }
}

const heading = 'm-0 text-[11px] font-mono uppercase tracking-wider text-[var(--color-text-muted)]';
</script>

<div class="grid gap-6 grid-cols-[minmax(0,3fr)_minmax(14rem,2fr)] items-start">
  <div class="flex flex-col gap-5 min-w-0">
    {#if facts.length > 0}
      <dl class="m-0 grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5 text-sm">
        {#each facts as fact}
          <dt class="text-[var(--color-text-muted)]">{fact.label}</dt>
          <dd class="m-0 select-text">
            {#if fact.link}
              <button type="button" class="bg-transparent border-0 p-0 cursor-pointer underline text-[var(--color-text-primary)]" onclick={() => onopen(fact.link ?? '')}>{fact.value}</button>
            {:else}
              {fact.value}
            {/if}
          </dd>
        {/each}
      </dl>
    {/if}

    {#if family.length > 0}
      <section class="flex flex-col gap-1.5">
        <h3 class={heading}>{t('family.heading')}</h3>
        <dl class="m-0 grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
          {#each byKin(family) as group (group.label)}
            <dt class="text-[var(--color-text-muted)]">{group.label}{group.members.length > 1 ? ` (${group.members.length})` : ''}</dt>
            <dd class="m-0 flex flex-wrap gap-x-3 gap-y-0.5">
              {#each group.members as relative (relative.id)}
                <button type="button" class="bg-transparent border-0 p-0 cursor-pointer underline text-[var(--color-text-primary)]" onclick={() => onopen(relative.id)}>{relative.name}</button>
              {/each}
            </dd>
          {/each}
        </dl>
        <div>
          <Button
            size="sm"
            icon="i-mingcute:git-branch-line"
            onclick={() => {
              graphMode.value = 'family';
              navigation.show('graph');
            }}>{t('family.open')}</Button>
        </div>
      </section>
    {/if}

    {#if kin.length > 0}
      <section class="flex flex-col gap-1.5">
        <h3 class={heading}>{t('family.factions')}</h3>
        <ul class="m-0 p-0 list-none flex flex-col gap-1 text-sm">
          {#each kin as item}
            <li class="flex gap-2">
              <span class="text-[var(--color-text-muted)]">{describeKin(item)}</span>
              <button type="button" class="bg-transparent border-0 p-0 cursor-pointer underline text-[var(--color-text-primary)]" onclick={() => onopen(item.other.id)}>{item.other.name}</button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if traits.length > 0}
      <section class="flex flex-col gap-1.5">
        <h3 class={heading}>{t('entity.traits')}</h3>
        <ul class="m-0 p-0 list-none flex flex-col gap-1 text-sm">
          {#each traits as trait}
            <li class="select-text"><span class="text-[var(--color-text-muted)]">{trait.kind}:</span> {trait.text}</li>
          {/each}
        </ul>
      </section>
    {/if}
  </div>

  <figure class="m-0 flex flex-col gap-2">
    {#if art}
      <button type="button" aria-label={art.asset.name} onclick={() => onopen(art.asset.id)} class="w-full h-[70vh] p-0 border-0 bg-transparent cursor-pointer">
        <AssetPreview
          entity={art.asset.id}
          mediaType={art.file?.media_type ?? null}
          name={art.asset.name}
          missing={art.missing}
        />
      </button>
    {:else}
      <div class="rounded-lg border border-dashed border-[var(--color-border-strong)] h-64 flex flex-col items-center justify-center gap-2 p-4 text-center">
        <span class="text-xs text-[var(--color-text-muted)]">{t('entity.noFullart')}</span>
        <Button icon="i-mingcute:upload-2-line" onclick={addArt}>{t('entity.addFullart')}</Button>
      </div>
    {/if}
  </figure>
</div>
