import { assistantTexts } from './assistant';
import { catalogTexts } from './catalog';
import { commonTexts } from './common';
import { consistencyTexts } from './consistency';
import { dataTexts } from './data';
import { defaultTexts } from './defaults';
import { dossierTexts } from './dossier';
import { entityTexts } from './entity';
import { graphTexts } from './graph';
import { historyTexts } from './history';
import { libraryTexts } from './library';
import { matrixTexts } from './matrix';
import { menuTexts } from './menu';
import { onboardingTexts } from './onboarding';
import { paletteTexts } from './palette';
import { projectTexts } from './project';
import { relationshipTexts } from './relationship';
import { shellTexts } from './shell';
import { structureTexts } from './structure';
import { tableTexts } from './table';
import { timelineTexts } from './timeline';

/** Every group of texts, one per area of the interface. A section lives in one group only. */
export const groups = [
  defaultTexts,
  commonTexts,
  shellTexts,
  projectTexts,
  entityTexts,
  catalogTexts,
  relationshipTexts,
  structureTexts,
  libraryTexts,
  graphTexts,
  matrixTexts,
  timelineTexts,
  consistencyTexts,
  dossierTexts,
  historyTexts,
  paletteTexts,
  dataTexts,
  onboardingTexts,
  assistantTexts,
  menuTexts,
  tableTexts,
] as const;

export type Texts = typeof defaultTexts &
  typeof commonTexts &
  typeof shellTexts &
  typeof projectTexts &
  typeof entityTexts &
  typeof catalogTexts &
  typeof relationshipTexts &
  typeof structureTexts &
  typeof libraryTexts &
  typeof graphTexts &
  typeof matrixTexts &
  typeof timelineTexts &
  typeof consistencyTexts &
  typeof dossierTexts &
  typeof historyTexts &
  typeof paletteTexts &
  typeof dataTexts &
  typeof onboardingTexts &
  typeof assistantTexts &
  typeof menuTexts &
  typeof tableTexts;
