import { tDynamic } from '@/shared/i18n';
import type { Relative } from '../api/graph-api';

/** What a relative is called, in their gender when the author recorded it. */
export function kinLabel(relative: Pick<Relative, 'kin' | 'gender'>): string {
  const key = relative.gender ? `${relative.kin}_${relative.gender}` : relative.kin;
  return tDynamic(`kin.${key}`, relative.kin);
}

/** Relatives under one label each, in the order the labels first appear. */
export function byKin(relatives: Relative[]): { label: string; members: Relative[] }[] {
  const groups = new Map<string, Relative[]>();
  for (const relative of relatives) {
    const label = kinLabel(relative);
    groups.set(label, [...(groups.get(label) ?? []), relative]);
  }
  return [...groups].map(([label, members]) => ({ label, members }));
}
