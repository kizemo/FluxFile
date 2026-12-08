// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// axe rule `aria-input-field-name` reported 10 unnamed `role="slider"` thumbs on
// the settings page: reka-ui renders `SliderThumb` as a bare <span role="slider">
// with no aria-label and no aria-labelledby, so every slider is mute for screen
// readers. The fix names each thumb through `aria-labelledby` pointing at the
// label span that already sits on the same row; this audit is the ratchet that
// keeps those ten references (and the shared component plumbing) in place.
//
// It is deliberately structural rather than a build: it fails when
//   * a <Slider> in one of the settings templates has no `thumb-labelledby`,
//   * the value is not a string literal,
//   * the value does not match a `:id` / `id` defined exactly once in the same
//     file on a `__label` span,
//   * `slider.vue` stops binding it to `SliderThumb`, or starts leaking it to
//     `SliderRoot` (which would render `thumblabelledby` on the root element).

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'vue/compiler-sfc';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));

const SLIDER_COMPONENT = 'src/components/ui/slider/slider.vue';

// Settings surfaces that render the unnamed thumbs. All three are scanned; a
// slider added here later is held to the same rule.
const TEMPLATES = [
  'src/modules/settings/ui/categories/appearance/visual-effects.vue',
  'src/modules/settings/ui/categories/appearance/visual-filters.vue',
  'src/modules/settings/ui/categories/appearance/tooltips.vue',
];

// The number of sliders known to need a name when this gate was introduced.
// A shrink means a slider (or its label) was removed without notice; growth is
// allowed as long as the new sliders are named too.
const MIN_NAMED_SLIDERS = 10;

const LABELLEDBY_PROP = 'thumb-labelledby';
const failures = [];

function fail(file, reason) {
  failures.push(`${file}:${reason}`);
}

function walk(node, visit) {
  visit(node);
  for (const child of node.children || []) walk(child, visit);
  for (const branch of node.branches || []) walk(branch, visit);
}

function staticContent(prop) {
  return prop.type === 6 && prop.value ? prop.value.content.trim() : '';
}

function lineOf(source, offset) {
  return source.slice(0, offset).split('\n').length;
}

// A bound prop written as `:name="'literal'"` (or the double-quoted form). The
// options API has no other way to pass a static string to a prop without a
// static attribute, so both spellings resolve here.
function literalFromExpression(exp) {
  if (!exp || exp.type !== 4) return '';
  const raw = exp.content.trim();
  const match = /^(['"])(.*)\1$/.exec(raw);
  return match ? match[2] : '';
}

function findProp(node, name) {
  return node.props.find(prop => prop.type === 7 && prop.arg && prop.arg.type === 4 && prop.arg.content === name);
}

function findStaticAttr(node, name) {
  return node.props.find(prop => prop.type === 6 && prop.name === name);
}

// Every id declared in the file, keyed by value, remembering how many times it
// is declared and what element carries it.
function collectIds(templateAst) {
  const ids = new Map();
  walk(templateAst, (node) => {
    if (node.type !== 1) return;
    const staticId = findStaticAttr(node, 'id');
    const boundId = findProp(node, 'id');
    const value = staticId ? staticContent(staticId) : literalFromExpression(boundId?.exp);
    if (!value) return;
    const entry = ids.get(value) || { count: 0, tag: node.tag, className: staticContent(findStaticAttr(node, 'class')) };
    entry.count += 1;
    ids.set(value, entry);
  });
  return ids;
}

function auditTemplate(relFile) {
  const absFile = path.join(ROOT, relFile);
  if (!fs.existsSync(absFile)) {
    fail(relFile, 'file is missing');
    return 0;
  }

  const source = fs.readFileSync(absFile, 'utf8');
  const { descriptor, errors } = parse(source, { filename: absFile });
  if (errors.length) {
    fail(relFile, `template does not parse: ${errors[0].message}`);
    return 0;
  }
  if (!descriptor.template) {
    fail(relFile, 'has no <template> block');
    return 0;
  }

  const ids = collectIds(descriptor.template.ast);
  let sliderCount = 0;

  walk(descriptor.template.ast, (node) => {
    if (node.type !== 1 || node.tag !== 'Slider') return;
    sliderCount += 1;
    const line = lineOf(source, node.loc.start.offset);

    const staticLabelledby = findStaticAttr(node, LABELLEDBY_PROP);
    const boundLabelledby = findProp(node, LABELLEDBY_PROP);
    if (!staticLabelledby && !boundLabelledby) {
      fail(relFile, `slider at line ${line} has no ${LABELLEDBY_PROP}`);
      return;
    }

    const labelledby = staticLabelledby
      ? staticContent(staticLabelledby)
      : literalFromExpression(boundLabelledby.exp);
    if (!labelledby) {
      fail(relFile, `slider at line ${line} has a non-literal ${LABELLEDBY_PROP}`);
      return;
    }

    const target = ids.get(labelledby);
    if (!target) {
      fail(relFile, `slider at line ${line} points at #${labelledby}, which no element in this file declares`);
      return;
    }
    if (target.count !== 1) {
      fail(relFile, `id "${labelledby}" is declared ${target.count} times; a label id must be unique in the file`);
      return;
    }
    if (target.tag !== 'span' || !target.className.split(/\s+/).some(token => token.endsWith('__label'))) {
      fail(relFile, `slider at line ${line} points at <${target.tag} class="${target.className}">, which is not a label span`);
    }
  });

  if (sliderCount === 0) fail(relFile, 'contains no <Slider>; the audit would silently pass');
  return sliderCount;
}

function auditSliderComponent() {
  const absFile = path.join(ROOT, SLIDER_COMPONENT);
  if (!fs.existsSync(absFile)) {
    fail(SLIDER_COMPONENT, 'file is missing');
    return;
  }

  const source = fs.readFileSync(absFile, 'utf8');
  const { descriptor, errors } = parse(source, { filename: absFile });
  if (errors.length) {
    fail(SLIDER_COMPONENT, `file does not parse: ${errors[0].message}`);
    return;
  }
  if (!descriptor.template || !descriptor.scriptSetup) {
    fail(SLIDER_COMPONENT, 'is missing a <template> or <script setup> block');
    return;
  }

  let thumbCount = 0;
  let namedThumbCount = 0;
  const rootNodes = [];
  walk(descriptor.template.ast, (node) => {
    if (node.type !== 1) return;
    if (node.tag === 'SliderRoot') rootNodes.push(node);
    if (node.tag !== 'SliderThumb') return;
    thumbCount += 1;
    const labelledby = findProp(node, 'aria-labelledby');
    if (labelledby && /thumbLabelledby/.test(labelledby.exp?.content || '')) namedThumbCount += 1;
  });

  if (rootNodes.length !== 1) {
    fail(SLIDER_COMPONENT, `expected exactly one <SliderRoot>, found ${rootNodes.length}`);
  }
  else {
    // A literal pass-through would put the attribute back on the root element.
    if (findStaticAttr(rootNodes[0], LABELLEDBY_PROP) || findProp(rootNodes[0], LABELLEDBY_PROP)) {
      fail(SLIDER_COMPONENT, 'passes thumb-labelledby through to the root element');
    }
    const rootBind = rootNodes[0].props.some(prop => prop.type === 7 && prop.arg === undefined);
    if (!rootBind) fail(SLIDER_COMPONENT, 'does not bind forwarded props to <SliderRoot>');
  }

  if (thumbCount === 0) fail(SLIDER_COMPONENT, 'renders no <SliderThumb>; the audit would silently pass');
  if (namedThumbCount !== thumbCount) {
    fail(SLIDER_COMPONENT, `${thumbCount - namedThumbCount} of ${thumbCount} <SliderThumb> do not bind aria-labelledby to thumbLabelledby`);
  }

  const script = descriptor.scriptSetup.content;
  const omitted = /const\s+(\w+)\s*=\s*reactiveOmit\(\s*props\s*,([\s\S]*?)\)/.exec(script);
  if (!omitted || !/'thumbLabelledby'/.test(omitted[2])) {
    fail(SLIDER_COMPONENT, 'does not reactiveOmit() thumbLabelledby from the props forwarded to SliderRoot');
  }
  else {
    const forwardedFrom = new RegExp(`useForwardPropsEmits\\(\\s*${omitted[1]}\\s*,`).test(script);
    if (!forwardedFrom) {
      fail(SLIDER_COMPONENT, 'forwards the raw props to SliderRoot instead of the omitting object');
    }
  }
}

let sliderTotal = 0;
for (const relFile of TEMPLATES) sliderTotal += auditTemplate(relFile);
auditSliderComponent();

if (sliderTotal < MIN_NAMED_SLIDERS) {
  fail(TEMPLATES[0], `found only ${sliderTotal} sliders across the settings templates; expected at least ${MIN_NAMED_SLIDERS}`);
}

if (failures.length > 0) {
  for (const failure of failures) console.log('SLIDER_NAMES_FAIL ' + failure);
  process.exit(1);
}

console.log(`SLIDER_NAMES_OK sliders=${sliderTotal} named=${sliderTotal}`);
