/** How the graph view shows the focus. Kept while the app runs, so leaving and returning stays. */
export const graphMode = $state<{ value: 'network' | 'family' }>({ value: 'network' });
