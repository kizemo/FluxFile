import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: '.',
  testMatch: 'theme-matrix.spec.ts',
  workers: 1,
  use: {
    baseURL: 'http://surface.local',
    channel: 'msedge',
    viewport: {
      width: 1440,
      height: 900,
    },
  },
});
