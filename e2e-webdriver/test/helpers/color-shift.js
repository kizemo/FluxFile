import fs from 'node:fs';
import { createRequire } from 'node:module';

// FORK-MODIFICATION 2026-12-08 (Task 17 fix, review I1): the pixelmatch gate
// (`threshold: 0.1` ⇒ maxDelta ≈ 35215 × 0.1² ≈ 352) structurally misses flat
// surface recolours of roughly 20/255 per channel: swapping the
// `afm-vivid-light` and `afm-cool-light` frames scores ratio 0.000879 < 0.001
// and passes. This helper is the second, independent gate — a per-channel hard
// delta count. Either gate failing fails the test.
//
// `e2e-visual/theme-matrix.spec.ts` uses the same helper with the same defaults
// so both visual layers share one criterion (dispatch §10.2).
const require = createRequire(import.meta.url);
const { PNG } = require('pngjs');

const DEFAULT_MIN_CHANNEL_DELTA = 12; // ≈ 4.7% of one 8-bit channel
const DEFAULT_MIN_SHIFT_PIXELS = 64; // 8×8 block of visibly shifted pixels

function decodePng(source) {
  return PNG.sync.read(Buffer.isBuffer(source) ? source : fs.readFileSync(source));
}

/**
 * Count pixels whose strongest 8-bit sRGB channel difference reaches
 * `minChannelDelta`.
 *
 * @param {string | Buffer} baselinePng baseline PNG path or encoded bytes
 * @param {string | Buffer} currentPng current PNG path or encoded bytes
 * @param {{ minChannelDelta?: number, minShiftPixels?: number }} [opts]
 * @returns {{ shiftPixels: number, ratio: number, minChannelDelta: number, minShiftPixels: number } | { error: 'SIZE_MISMATCH' }}
 */
export function countColorShiftPixels(baselinePng, currentPng, opts = {}) {
  const minChannelDelta = opts.minChannelDelta ?? DEFAULT_MIN_CHANNEL_DELTA;
  const minShiftPixels = opts.minShiftPixels ?? DEFAULT_MIN_SHIFT_PIXELS;

  const baseline = decodePng(baselinePng);
  const current = decodePng(currentPng);
  if (baseline.width !== current.width || baseline.height !== current.height) {
    return { error: 'SIZE_MISMATCH' };
  }

  const totalPixels = baseline.width * baseline.height;
  const a = baseline.data;
  const b = current.data;
  let shiftPixels = 0;

  for (let index = 0; index < totalPixels; index += 1) {
    const offset = index * 4;
    const dr = Math.abs(a[offset] - b[offset]);
    const dg = Math.abs(a[offset + 1] - b[offset + 1]);
    const db = Math.abs(a[offset + 2] - b[offset + 2]);
    const delta = Math.max(dr, dg, db);
    if (delta >= minChannelDelta) {
      shiftPixels += 1;
    }
  }

  return {
    shiftPixels,
    ratio: shiftPixels / totalPixels,
    minChannelDelta,
    minShiftPixels,
  };
}
