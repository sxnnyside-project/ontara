import type { TextGroup } from '../define';

/** Texts shared by every part of the interface: actions, states of the application, time. */
export const commonTexts = {
  errors: {
    not_a_project: {
      en: 'That folder is not an Ontara project. Choose a folder ending in .ontara.',
      es: 'Esa carpeta no es un proyecto de Ontara. Elige una carpeta que termine en .ontara.',
    },
    location_not_empty: {
      en: 'That folder is not empty. Choose another location.',
      es: 'Esa carpeta no está vacía. Elige otra ubicación.',
    },
    project_exists: {
      en: 'There is already a project there. Open it or choose another name.',
      es: 'Ahí ya hay un proyecto. Ábrelo o elige otro nombre.',
    },
    migration_required: {
      en: 'This project comes from an older version and must be updated before opening.',
      es: 'Este proyecto es de una versión anterior y hay que actualizarlo antes de abrirlo.',
    },
    no_project: {
      en: 'Open or create a project first.',
      es: 'Primero abre o crea un proyecto.',
    },
    unreadable_spreadsheet: {
      en: 'That file could not be read. Use an Excel, OpenDocument or CSV file under 20 MB.',
      es: 'No se pudo leer ese archivo. Usa un Excel, OpenDocument o CSV de menos de 20 MB.',
    },
    asset_missing: {
      en: 'The file is no longer in the project folder.',
      es: 'El archivo ya no está en la carpeta del proyecto.',
    },
    editorial_children_remain: {
      en: 'This section still has sections inside. Move or remove them first.',
      es: 'Esta sección todavía tiene secciones dentro. Muévelas o quítalas primero.',
    },
    built_in: {
      en: 'Built-in entries cannot be removed.',
      es: 'Las entradas incluidas en Ontara no se pueden quitar.',
    },
  },
  common: {
    appName: { en: 'Ontara', es: 'Ontara' },
    search: { en: 'Search', es: 'Buscar' },
    themeDark: { en: 'Switch to Midnight mode (dark)', es: 'Cambiar a modo Midnight (oscuro)' },
    themeLight: { en: 'Switch to Galley mode (light)', es: 'Cambiar a modo Galera (claro)' },
    language: { en: 'Language', es: 'Idioma' },
    loading: { en: 'Loading…', es: 'Cargando…' },
    inspect: { en: 'Inspect', es: 'Inspeccionar' },
    edit: { en: 'Edit', es: 'Editar' },
    add: { en: 'Add', es: 'Añadir' },
    cancel: { en: 'Cancel', es: 'Cancelar' },
    dismiss: { en: 'Dismiss', es: 'Descartar' },
    close: { en: 'Close', es: 'Cerrar' },
    save: { en: 'Save', es: 'Guardar' },
    remove: { en: 'Remove', es: 'Quitar' },
    discard: { en: 'Discard changes', es: 'Descartar cambios' },
    unsaved: { en: 'Unsaved changes', es: 'Cambios sin guardar' },
  },
  time: {
    words: { en: 'In words', es: 'En palabras' },
    day: { en: 'Day', es: 'Día' },
    moment: { en: 'Moment', es: 'Momento' },
    from: { en: 'From', es: 'Desde' },
    until: { en: 'Until', es: 'Hasta' },
    openStart: {
      en: 'Leave empty if it has no known start.',
      es: 'Déjalo vacío si no tiene un inicio conocido.',
    },
    openEnd: { en: 'Leave empty if it has not ended.', es: 'Déjalo vacío si no ha terminado.' },
    unconstrained: { en: 'Not tied to the timeline', es: 'Sin lugar en la línea de tiempo' },
    unknown: { en: 'Date not known yet', es: 'Fecha aún desconocida' },
    at: { en: 'At a moment', es: 'En un momento' },
    span: { en: 'Over a span', es: 'Durante un periodo' },
  },
  status: {
    localProject: { en: 'Local project', es: 'Proyecto local' },
    types: { en: 'entity types', es: 'tipos de entidad' },
  },
  picker: {
    search: { en: 'Type to narrow the list', es: 'Escribe para filtrar la lista' },
    choose: { en: 'Choose', es: 'Elegir' },
    none: { en: 'Nobody chosen', es: 'Nadie elegido' },
  },
} satisfies TextGroup;
