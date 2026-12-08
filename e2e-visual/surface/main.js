import '../../src/styles/index.css';
import { AFM_THEMES, getAfmTheme } from '../../src/modules/themes/afm-themes';
import contract from '../../docs/brand/token-contract.json';

const params = new URLSearchParams(window.location.search);
const id = params.get('afm-theme') || 'afm-warm-light';
const root = document.documentElement;

if (id === 'light' || id === 'dark') {
  root.classList.toggle('dark', id === 'dark');
  delete root.dataset.afmTheme;
}
else {
  const theme = getAfmTheme(id);
  if (!theme) throw new Error('UNKNOWN_THEME: ' + id);
  const allKeys = new Set();
  for (const t of AFM_THEMES) for (const k of Object.keys(t.variables)) allKeys.add(k);
  for (const k of allKeys) root.style.removeProperty(k);
  root.classList.toggle('dark', theme.baseTheme === 'dark');
  for (const [k, v] of Object.entries(theme.variables)) root.style.setProperty(k, v);
  root.dataset.afmTheme = id;
}

const swatches = document.getElementById('token-swatches');
if (!swatches) throw new Error('NO_SWATCH_CONTAINER');
for (const name of contract.requiredColorTokens) {
  const div = document.createElement('div');
  div.className = 'token-swatch';
  div.dataset.token = name;
  div.style.background = `hsl(var(${name}))`;
  div.title = name;
  swatches.appendChild(div);
}
