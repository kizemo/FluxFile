// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  LAYOUT_SIDEBAR_SECTION_IDS,
  LAYOUT_TOOLBAR_BUTTON_IDS,
  createDefaultLayoutEditorSettings,
  getLayoutEditorResetEntries,
  isSidebarSectionVisible,
  isToolbarButtonVisible,
} from '../layout-editor';
import type { LayoutEditorSettings } from '@/types/user-settings';

describe('layout editor visibility', () => {
  it('lists exactly the sidebar sections and toolbar buttons the UI controls', () => {
    expect([...LAYOUT_SIDEBAR_SECTION_IDS]).toEqual([
      'quickAccess',
      'personal',
      'remote',
      'drives',
    ]);
    expect([...LAYOUT_TOOLBAR_BUTTON_IDS]).toEqual([
      'commandPalette',
      'lanShare',
      'statusCenter',
      'globalSearch',
    ]);
  });

  it('defaults every section and button to visible', () => {
    const defaults = createDefaultLayoutEditorSettings();

    for (const id of LAYOUT_SIDEBAR_SECTION_IDS) {
      expect(defaults.sidebarSections[id]).toBe(true);
    }

    for (const id of LAYOUT_TOOLBAR_BUTTON_IDS) {
      expect(defaults.toolbarButtons[id]).toBe(true);
    }
  });

  it('returns a fresh object so callers cannot mutate the shared defaults', () => {
    const first = createDefaultLayoutEditorSettings();
    first.sidebarSections.quickAccess = false;

    const second = createDefaultLayoutEditorSettings();
    expect(second.sidebarSections.quickAccess).toBe(true);
  });

  // 判别性用例：判据必须是「不严格等于 false」，而不是「严格等于 true」。
  // 否则升级装机（缺键 / undefined）会被误判成隐藏，一开应用侧栏就少几块。
  describe('isSidebarSectionVisible', () => {
    it('treats missing settings and missing fields as visible', () => {
      expect(isSidebarSectionVisible(undefined, 'quickAccess')).toBe(true);
      expect(isSidebarSectionVisible(null, 'quickAccess')).toBe(true);
      expect(isSidebarSectionVisible({} as LayoutEditorSettings, 'quickAccess')).toBe(true);
      expect(isSidebarSectionVisible(
        {
          sidebarSections: {},
          toolbarButtons: {},
        } as LayoutEditorSettings,
        'remote',
      )).toBe(true);
    });

    it('hides only when the field is explicitly false', () => {
      const settings = createDefaultLayoutEditorSettings();
      settings.sidebarSections.personal = false;

      expect(isSidebarSectionVisible(settings, 'personal')).toBe(false);
      expect(isSidebarSectionVisible(settings, 'remote')).toBe(true);
    });
  });

  describe('isToolbarButtonVisible', () => {
    it('treats missing settings and missing fields as visible', () => {
      expect(isToolbarButtonVisible(undefined, 'globalSearch')).toBe(true);
      expect(isToolbarButtonVisible(null, 'globalSearch')).toBe(true);
      expect(isToolbarButtonVisible({} as LayoutEditorSettings, 'globalSearch')).toBe(true);
      expect(isToolbarButtonVisible(
        {
          sidebarSections: {},
          toolbarButtons: {},
        } as LayoutEditorSettings,
        'commandPalette',
      )).toBe(true);
    });

    it('hides only when the field is explicitly false', () => {
      const settings = createDefaultLayoutEditorSettings();
      settings.toolbarButtons.statusCenter = false;

      expect(isToolbarButtonVisible(settings, 'statusCenter')).toBe(false);
      expect(isToolbarButtonVisible(settings, 'lanShare')).toBe(true);
    });
  });

  it('reset entries cover every key and restore all to true', () => {
    const entries = getLayoutEditorResetEntries();

    expect(entries).toHaveLength(
      LAYOUT_SIDEBAR_SECTION_IDS.length + LAYOUT_TOOLBAR_BUTTON_IDS.length,
    );

    const byKey = new Map(entries.map(entry => [entry.key, entry.value]));

    for (const id of LAYOUT_SIDEBAR_SECTION_IDS) {
      expect(byKey.get(`layoutEditor.sidebarSections.${id}`)).toBe(true);
    }

    for (const id of LAYOUT_TOOLBAR_BUTTON_IDS) {
      expect(byKey.get(`layoutEditor.toolbarButtons.${id}`)).toBe(true);
    }
  });
});
