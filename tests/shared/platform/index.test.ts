import { expect, test } from 'bun:test';
import { hasMod } from '../../../src/shared/platform';

test('the primary modifier is ⌘ on macOS and Ctrl elsewhere', () => {
  const command = { metaKey: true, ctrlKey: false };
  const control = { metaKey: false, ctrlKey: true };
  expect(hasMod(command, true)).toBe(true);
  expect(hasMod(control, true)).toBe(false);
  expect(hasMod(control, false)).toBe(true);
  expect(hasMod(command, false)).toBe(false);
});
