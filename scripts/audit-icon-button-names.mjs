import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'vue/compiler-sfc';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const STRICT = process.argv.includes('--strict');
const NAME_PROPS = new Set(['aria-label', 'aria-labelledby', 'title']);

function walkVue(dir, out) {
  const ents = fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name));
  for (const ent of ents) {
    const p = path.join(dir, ent.name);
    if (ent.isDirectory()) walkVue(p, out);
    else if (ent.isFile() && ent.name.endsWith('.vue')) out.push(p);
  }
  return out;
}

const audit = { total: 0, named: 0, unnamed: [] };

function visit(node, file, source) {
  if (node.type === 1) {
    const isIcon = node.props.some(p =>
      (p.type === 6 && p.name === 'size' && p.value && p.value.content === 'icon')
      || (p.type === 7 && p.arg && p.arg.type === 4 && p.arg.content === 'size'
        && p.exp && p.exp.type === 4 && /^['"]icon['"]$/.test(p.exp.content.trim())),
    );
    if (isIcon) {
      audit.total += 1;
      const hasName = node.props.some(p =>
        (p.type === 6 && NAME_PROPS.has(p.name) && p.value && p.value.content.trim() !== '')
        || (p.type === 7 && p.arg && p.arg.type === 4 && NAME_PROPS.has(p.arg.content)),
      );
      if (hasName) {
        audit.named += 1;
      }
      else {
        const insertOffset = node.props.length
          ? Math.max(...node.props.map(p => p.loc.end.offset))
          : node.loc.start.offset + 1 + node.tag.length;
        const line = source.slice(0, node.loc.start.offset).split('\n').length;
        audit.unnamed.push({
          file: path.relative(ROOT, file).split(path.sep).join('/'),
          line,
          tag: node.tag,
          insertOffset,
        });
      }
    }
  }
  for (const child of node.children || []) visit(child, file, source);
  for (const branch of node.branches || []) visit(branch, file, source);
}

for (const file of walkVue(path.join(ROOT, 'src'), [])) {
  const source = fs.readFileSync(file, 'utf8');
  const { descriptor, errors } = parse(source, { filename: file });
  if (errors.length) throw new Error('PARSE_ERROR ' + file + ' ' + errors[0].message);
  if (descriptor.template) visit(descriptor.template.ast, file, source);
}

audit.unnamed.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
fs.writeFileSync(path.join(ROOT, 'docs', 'brand', 'icon-button-audit.json'), JSON.stringify(audit, null, 2) + '\n');
console.log('ICON_AUDIT total=' + audit.total + ' named=' + audit.named + ' unnamed=' + audit.unnamed.length);
if (STRICT && audit.unnamed.length > 0) process.exit(1);
