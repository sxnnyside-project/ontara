import type { TextGroup } from '../define';

/** The native menu bar on macOS. */
export const menuTexts = {
  menu: {
    about: { en: 'About Ontara', es: 'Acerca de Ontara' },
    settings: { en: 'Settings…', es: 'Ajustes…' },
    services: { en: 'Services', es: 'Servicios' },
    hide: { en: 'Hide Ontara', es: 'Ocultar Ontara' },
    hideOthers: { en: 'Hide Others', es: 'Ocultar otros' },
    showAll: { en: 'Show All', es: 'Mostrar todo' },
    quit: { en: 'Quit Ontara', es: 'Salir de Ontara' },
    file: { en: 'File', es: 'Archivo' },
    closeWindow: { en: 'Close Window', es: 'Cerrar ventana' },
    edit: { en: 'Edit', es: 'Edición' },
    undo: { en: 'Undo', es: 'Deshacer' },
    redo: { en: 'Redo', es: 'Rehacer' },
    cut: { en: 'Cut', es: 'Cortar' },
    copy: { en: 'Copy', es: 'Copiar' },
    paste: { en: 'Paste', es: 'Pegar' },
    selectAll: { en: 'Select All', es: 'Seleccionar todo' },
    find: { en: 'Find…', es: 'Buscar…' },
    view: { en: 'View', es: 'Vista' },
    fullscreen: { en: 'Enter Full Screen', es: 'Pantalla completa' },
    window: { en: 'Window', es: 'Ventana' },
    minimize: { en: 'Minimize', es: 'Minimizar' },
    zoom: { en: 'Zoom', es: 'Zoom' },
  },
} as const satisfies TextGroup;
