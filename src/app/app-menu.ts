import { isTauri } from '@tauri-apps/api/core';
import { Menu, MenuItem, PredefinedMenuItem, Submenu } from '@tauri-apps/api/menu';
import { t } from '@/shared/i18n';
import { isMac } from '@/shared/platform';

interface Item {
  text: string;
  accelerator?: string;
  action: () => void;
}

export interface AppMenuActions {
  views: Item[];
  newEntity: () => void;
  settings: () => void;
  data: () => void;
  close: () => void;
  find: () => void;
  navigator: () => void;
  theme: () => void;
}

/**
 * Puts the open project's actions in the macOS menu bar, in the current language. Returns the
 * function that gives the default menu back. Other systems keep their window without a menu.
 */
export function installAppMenu(actions: AppMenuActions): () => void {
  if (!isMac || !isTauri()) return () => {};

  const item = (text: string, action: () => void, accelerator?: string) =>
    MenuItem.new({ text, action, ...(accelerator ? { accelerator } : {}) });
  type Kind = Extract<Parameters<typeof PredefinedMenuItem.new>[0], { item?: unknown }>['item'];
  const native = (kind: Kind, text?: string) =>
    PredefinedMenuItem.new({ item: kind, ...(text ? { text } : {}) });
  const separator = () => native('Separator');
  const submenu = async (text: string, items: Promise<MenuItem | PredefinedMenuItem>[]) =>
    Submenu.new({ text, items: await Promise.all(items) });

  // The texts are read now, so a change of language runs the caller's effect again.
  const menus = [
    submenu('Ontara', [
      native({ About: { name: 'Ontara' } }, t('menu.about')),
      separator(),
      item(t('menu.settings'), actions.settings, 'CmdOrCtrl+,'),
      separator(),
      native('Services', t('menu.services')),
      native('Hide', t('menu.hide')),
      native('HideOthers', t('menu.hideOthers')),
      native('ShowAll', t('menu.showAll')),
      separator(),
      native('Quit', t('menu.quit')),
    ]),
    submenu(t('menu.file'), [
      item(t('palette.newEntity'), actions.newEntity, 'CmdOrCtrl+N'),
      item(t('data.open'), actions.data),
      separator(),
      item(t('palette.closeProject'), actions.close),
      native('CloseWindow', t('menu.closeWindow')),
    ]),
    // Without these native items the webview gets no clipboard shortcuts on macOS.
    submenu(t('menu.edit'), [
      native('Undo', t('menu.undo')),
      native('Redo', t('menu.redo')),
      separator(),
      native('Cut', t('menu.cut')),
      native('Copy', t('menu.copy')),
      native('Paste', t('menu.paste')),
      native('SelectAll', t('menu.selectAll')),
      separator(),
      item(t('menu.find'), actions.find, 'CmdOrCtrl+K'),
    ]),
    submenu(t('menu.view'), [
      ...actions.views.map((view) => item(view.text, view.action, view.accelerator)),
      separator(),
      item(t('palette.toggleNavigator'), actions.navigator, 'CmdOrCtrl+B'),
      item(t('palette.toggleTheme'), actions.theme),
      native('Fullscreen', t('menu.fullscreen')),
    ]),
    submenu(t('menu.window'), [
      native('Minimize', t('menu.minimize')),
      native('Maximize', t('menu.zoom')),
    ]),
  ];

  let gone = false;
  void Promise.all(menus)
    .then(async (items) => {
      const menu = await Menu.new({ items });
      if (!gone) await menu.setAsAppMenu();
    })
    .catch((error) => console.error('menu', error));

  return () => {
    gone = true;
    void Menu.default().then((menu) => menu.setAsAppMenu());
  };
}
