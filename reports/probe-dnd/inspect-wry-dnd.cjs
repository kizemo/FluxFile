// Probe: locate the Windows drag-and-drop handler in the locally cached
// tauri-runtime-wry / wry sources, and report the locked versions.
// ASCII only on purpose (Windows console codepage).
const fs = require('fs');
const path = require('path');

const repo = path.resolve(__dirname, '..', '..');
const lockPath = path.join(repo, 'src-tauri', 'Cargo.lock');
const lock = fs.readFileSync(lockPath, 'utf8');

for (const name of ['tauri-runtime-wry', 'wry', 'tauri', 'tao']) {
  const re = new RegExp('name = "' + name + '"\\r?\\nversion = "([^"]+)"');
  const m = lock.match(re);
  console.log('LOCK', name, m ? m[1] : 'NOT_FOUND');
}

const root = path.join(process.env.USERPROFILE || '', '.cargo', 'registry', 'src');
if (!fs.existsSync(root)) {
  console.log('NO_REGISTRY', root);
  process.exit(0);
}

const wanted = /^(tauri-runtime-wry|wry)-/;
const hitRe = /DragEnter|DragOver|accept_file|has_files|dragged_files|files\.is_empty|FileDrop/i;

for (const d of fs.readdirSync(root)) {
  const sub = path.join(root, d);
  if (!fs.statSync(sub).isDirectory()) continue;
  for (const e of fs.readdirSync(sub)) {
    if (!wanted.test(e)) continue;
    const dir = path.join(sub, e);
    console.log('DIR', dir);
    const walk = (dir2) => {
      for (const f of fs.readdirSync(dir2, { withFileTypes: true })) {
        const fp = path.join(dir2, f.name);
        if (f.isDirectory()) {
          walk(fp);
        }
        else if (/\.rs$/.test(f.name)) {
          const s = fs.readFileSync(fp, 'utf8');
          if (hitRe.test(s)) {
            console.log('  HIT', path.relative(dir, fp));
          }
        }
      }
    };
    const sdir = path.join(dir, 'src');
    if (fs.existsSync(sdir)) walk(sdir);
  }
}
