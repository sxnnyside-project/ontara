import '@fontsource/newsreader/index.css';
import '@fontsource/geist-sans/index.css';
import '@fontsource/geist-mono/index.css';
import 'virtual:uno.css';
import './tokens.css';

import { mount } from 'svelte';
import { isMac } from '@/shared/platform';
import { theme } from '@/shared/theme';
import App from './app.svelte';

const target = document.getElementById('app');
if (!target) {
  throw new Error('Missing #app mount point in index.html');
}

if (isMac) document.documentElement.dataset.platform = 'mac';
theme.start();

mount(App, { target });
