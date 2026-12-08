import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'vue/compiler-sfc';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const STRICT = process.argv.includes('--strict');
const NAME_PROPS = new Set(['aria-label', 'aria-labelledby', 'title']);

function argValue(flag, fallback) {
  const idx = process.argv.indexOf(flag);
  if (idx !== -1 && process.argv[idx + 1]) return process.argv[idx + 1];
  return fallback;
}

const SRC_DIR = path.resolve(ROOT, argValue('--target', 'src'));
const OUT_FILE = path.resolve(ROOT, argValue('--out', path.join('docs', 'brand', 'icon-button-audit.json')));
// The baseline below is scoped to this repository's own source tree; audits run
// against an external --target must not report every baseline entry as stale.
const REPO_SCAN = SRC_DIR === path.join(ROOT, 'src');

// Pre-existing icon-only buttons that still have no accessible name. They are
// outside the scope of the current a11y fix, so they are baselined instead of
// fixed; the ratchet below only fails on unnamed buttons that are NOT listed
// here. This list may only shrink: when one of these buttons gets a name, its
// line must be deleted in the same change.
const KNOWN_UNNAMED = new Set([
  'src/components/ui/tag-selector/tag-selector.vue|button|tag-selector__checkbox|CheckIcon',
  'src/modules/extensions/components/extension-modal-header.vue|button|ext-modal-header__action|ArrowLeftIcon',
  'src/modules/extensions/components/extension-modal-header.vue|button|ext-modal-header__action|XIcon',
  'src/modules/home/components/drives-section.vue|Button|drives-section__add-button|PlusIcon',
  'src/modules/home/components/user-directories-section.vue|Button|user-directories-section__add-button|PlusIcon',
  'src/modules/home/components/user-directories-section.vue|Button||Settings2Icon',
  'src/modules/lan-share/lan-share-toolbar-button.vue|button|lan-share-toolbar__info-icon|InfoIcon',
  'src/modules/navigator/components/clipboard-toolbar/clipboard-toolbar.vue|Button|clipboard-toolbar__button|EllipsisVerticalIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button||PencilIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button||TextCursorInputIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button||FolderInputIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button||LinkIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button||ClipboardPasteIcon',
  'src/modules/navigator/components/file-browser/file-browser-actions-menu.vue|Button|file-browser-actions-menu__action--danger|Trash2Icon',
  'src/modules/navigator/components/file-browser/file-browser-open-with-dialog.vue|Button||PlayIcon',
  'src/modules/navigator/components/file-browser/file-browser-open-with-dialog.vue|Button||InfoIcon',
  'src/modules/navigator/components/file-browser/file-browser-open-with-dialog.vue|Button|custom-command-dialog__delete-btn|Trash2Icon',
  'src/modules/navigator/components/info-panel/info-panel-properties.vue|Button|info-panel-properties__cancel-btn|XIcon',
  'src/modules/navigator/components/info-panel/info-panel-properties.vue|Button|info-panel-properties__recalculate-btn|RefreshCwIcon',
  'src/modules/navigator/components/info-panel/info-panel-properties.vue|Button|info-panel-properties__recalculate-btn info-panel-properties__recalculate-btn--prominent|RefreshCwIcon',
  'src/modules/navigator/components/info-panel/info-panel.vue|Button|info-panel__expand-btn|InfoIcon',
]);

function walkVue(dir, out) {
  const ents = fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name));
  for (const ent of ents) {
    const p = path.join(dir, ent.name);
    if (ent.isDirectory()) walkVue(p, out);
    else if (ent.isFile() && ent.name.endsWith('.vue')) out.push(p);
  }
  return out;
}

function staticAttr(node, name) {
  const p = node.props.find(prop => prop.type === 6 && prop.name === name);
  return p && p.value ? p.value.content.trim() : '';
}

function boundAttr(node, name) {
  const p = node.props.find(prop => prop.type === 7 && prop.arg && prop.arg.type === 4 && prop.arg.content === name);
  if (!p) return '';
  return p.exp ? p.exp.content.trim() : 'true';
}

function hasName(node) {
  return node.props.some(prop =>
    (prop.type === 6 && NAME_PROPS.has(prop.name) && prop.value && prop.value.content.trim() !== '')
    || (prop.type === 7 && prop.arg && prop.arg.type === 4 && NAME_PROPS.has(prop.arg.content)),
  );
}

function isIconSized(node) {
  return node.props.some(prop =>
    (prop.type === 6 && prop.name === 'size' && prop.value && prop.value.content === 'icon')
    || (prop.type === 7 && prop.arg && prop.arg.type === 4 && prop.arg.content === 'size'
      && prop.exp && prop.exp.type === 4 && /^['"]icon['"]$/.test(prop.exp.content.trim())),
  );
}

function isAriaHidden(node) {
  return staticAttr(node, 'aria-hidden') === 'true' || boundAttr(node, 'aria-hidden') === 'true';
}

function isButtonLike(node) {
  return node.tag === 'button' || node.tag === 'Button';
}

function significantChildren(node) {
  return (node.children || []).filter((child) => {
    if (child.type === 2) return child.content.trim() !== '';
    if (child.type === 3) return false;
    return true;
  });
}

function isIconElement(node) {
  if (node.type !== 1) return false;
  return node.tag === 'svg' || /Icon$/.test(node.tag);
}

// A button whose entire visible content is one or more icon components is
// unreachable for screen readers unless it carries a name of its own.
function iconOnlyChildren(node) {
  if (!isButtonLike(node)) return null;
  const kids = significantChildren(node);
  if (kids.length === 0) return null;
  if (!kids.every(isIconElement)) return null;
  return kids.map(kid => kid.tag);
}

const audit = { total: 0, named: 0, unnamed: [] };
const scannedFiles = [];

function visit(node, file, source, hiddenByAncestor) {
  if (node.type === 1) {
    const hidden = hiddenByAncestor || isAriaHidden(node);
    const iconSized = isIconSized(node);
    const iconTags = iconOnlyChildren(node);
    const isCandidate = iconSized || (iconTags !== null && !hidden);
    if (isCandidate) {
      audit.total += 1;
      if (hasName(node)) {
        audit.named += 1;
      }
      else {
        const insertOffset = node.props.length
          ? Math.max(...node.props.map(prop => prop.loc.end.offset))
          : node.loc.start.offset + 1 + node.tag.length;
        const relFile = path.relative(ROOT, file).split(path.sep).join('/');
        const cls = [staticAttr(node, 'class'), boundAttr(node, 'class')].filter(Boolean).join(' ');
        const sig = [relFile, node.tag, cls, (iconTags || []).join('+')].join('|');
        audit.unnamed.push({
          file: relFile,
          line: source.slice(0, node.loc.start.offset).split('\n').length,
          tag: node.tag,
          rule: iconSized ? 'size-icon' : 'icon-only',
          class: cls,
          iconChildren: iconTags || [],
          known: KNOWN_UNNAMED.has(sig),
          sig,
          insertOffset,
        });
      }
    }
  }
  const nextHidden = node.type === 1 ? (hiddenByAncestor || isAriaHidden(node)) : hiddenByAncestor;
  for (const child of node.children || []) visit(child, file, source, nextHidden);
  for (const branch of node.branches || []) visit(branch, file, source, nextHidden);
}

for (const file of walkVue(SRC_DIR, [])) {
  const source = fs.readFileSync(file, 'utf8');
  const { descriptor, errors } = parse(source, { filename: file });
  if (errors.length) throw new Error('PARSE_ERROR ' + file + ' ' + errors[0].message);
  if (descriptor.template) {
    scannedFiles.push(path.relative(ROOT, file).split(path.sep).join('/'));
    visit(descriptor.template.ast, file, source, false);
  }
}

audit.unnamed.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
const known = audit.unnamed.filter(entry => entry.known);
const fresh = audit.unnamed.filter(entry => !entry.known);
const knownSignatures = new Set(known.map(entry => entry.sig));
const stale = REPO_SCAN ? [...KNOWN_UNNAMED].filter(sig => !knownSignatures.has(sig)) : [];

fs.mkdirSync(path.dirname(OUT_FILE), { recursive: true });
fs.writeFileSync(OUT_FILE, JSON.stringify({
  total: audit.total,
  named: audit.named,
  unnamed: audit.unnamed,
  knownCount: known.length,
  newCount: fresh.length,
}, null, 2) + '\n');

console.log(
  'ICON_AUDIT total=' + audit.total
  + ' named=' + audit.named
  + ' unnamed=' + audit.unnamed.length
  + ' known=' + known.length
  + ' new=' + fresh.length,
);
for (const entry of fresh) {
  console.log('ICON_AUDIT_UNNAMED ' + entry.file + ':' + entry.line + ' <' + entry.tag + '> rule=' + entry.rule);
}
for (const sig of stale) {
  console.log('ICON_AUDIT_STALE_BASELINE ' + sig);
}
if (STRICT && fresh.length > 0) process.exit(1);
if (STRICT && stale.length > 0) process.exit(1);
