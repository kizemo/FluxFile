// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Sigma File Manager contributors

import { describe, expect, it } from 'vitest';
import { i18n } from '@/localization';
import { translateArchiveErrorMessage } from '../translate-archive-error-message';

describe('translateArchiveErrorMessage', () => {
  it('maps encrypted archive browse errors to the encrypted message', () => {
    expect(translateArchiveErrorMessage('Failed to open 7z archive: PasswordRequired'))
      .toBe(i18n.global.t('fileBrowser.archive.errors.encryptedArchive'));
    expect(translateArchiveErrorMessage('Failed to open rar archive: encrypted archive'))
      .toBe(i18n.global.t('fileBrowser.archive.errors.encryptedArchive'));
  });

  it('maps unsupported format markers to the unsupported message', () => {
    expect(translateArchiveErrorMessage('__ARCHIVE_BROWSE_UNSUPPORTED__: Only zip can be browsed'))
      .toBe(i18n.global.t('fileBrowser.archive.errors.unsupportedFormat'));
  });

  it('maps damaged or incomplete archive read failures to the damaged message', () => {
    expect(translateArchiveErrorMessage('Failed to read archive: invalid Zip archive: Could not find central directory end'))
      .toBe(i18n.global.t('fileBrowser.archive.errors.damagedOrIncompleteArchive'));
  });

  it('keeps unrelated or missing-file errors unchanged', () => {
    const missingFile = 'Failed to open archive: No such file or directory (os error 2)';
    expect(translateArchiveErrorMessage(missingFile)).toBe(missingFile);
  });
});
