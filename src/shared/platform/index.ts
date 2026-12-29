/** Whether the webview runs on macOS. */
export const isMac = typeof navigator !== 'undefined' && /mac/i.test(navigator.platform);

/** The primary modifier as shortcuts are written in the interface. */
export const MOD = isMac ? '⌘' : 'Ctrl+';

/**
 * Whether the platform's primary modifier is held: ⌘ on macOS, Ctrl elsewhere. Ctrl on macOS
 * belongs to text editing (Ctrl+K, Ctrl+N), so it does not count there.
 */
export function hasMod(event: { metaKey: boolean; ctrlKey: boolean }, mac = isMac): boolean {
  return mac ? event.metaKey : event.ctrlKey;
}
