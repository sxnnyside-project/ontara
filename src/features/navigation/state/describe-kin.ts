import { catalog } from '@/features/catalog';
import { t } from '@/shared/i18n';
import type { Connection } from '../api/navigation-api';

export type KinConnection = Extract<
  Connection,
  { via: 'parent_of' | 'child_of' | 'partner_of' | 'member_of' | 'has_member' }
>;

export function isKin(connection: Connection): connection is KinConnection {
  return ['parent_of', 'child_of', 'partner_of', 'member_of', 'has_member'].includes(
    connection.via,
  );
}

/** How a family or faction link reads from the entity being looked at. */
export function describeKin(connection: KinConnection): string {
  switch (connection.via) {
    case 'parent_of':
      return t('links.parentOf', { kind: catalog.termLabel('family_tie_kind', connection.tie) });
    case 'child_of':
      return t('links.childOf', { kind: catalog.termLabel('family_tie_kind', connection.tie) });
    case 'partner_of':
      return catalog.termLabel('partnership_kind', connection.partnership);
    case 'member_of':
    case 'has_member': {
      const label = connection.via === 'member_of' ? t('links.memberOf') : t('links.hasMember');
      return connection.role ? `${label} · ${connection.role}` : label;
    }
  }
}
