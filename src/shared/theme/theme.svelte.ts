const system =
  typeof matchMedia === 'function' ? matchMedia('(prefers-color-scheme: light)') : null;

let dark = $state(!system?.matches);
let chosen = false;

function apply(next: boolean) {
  dark = next;
  if (next) document.documentElement.removeAttribute('data-theme');
  else document.documentElement.setAttribute('data-theme', 'light');
}

/** Follows the system appearance until the author picks one for this session. */
export const theme = {
  get dark() {
    return dark;
  },
  start() {
    apply(dark);
    system?.addEventListener('change', (event) => {
      if (!chosen) apply(!event.matches);
    });
  },
  toggle() {
    chosen = true;
    apply(!dark);
  },
};
