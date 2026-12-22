# @fluxfile/api

Type definitions and the extension manifest JSON schema for [FluxFile](https://github.com/kizemo/FluxFile) extensions.

## Install

```bash
npm install -D @fluxfile/api
```

Add a `devDependency` only; the host does not run `npm install` for installed extensions.

## TypeScript

Import types for entrypoints and helpers. The global `fluxfile` object is declared in this package. The legacy `sigma` global and `SigmaExtensionAPI` type are retained as compatibility aliases for one release cycle.

```ts
import type { ExtensionActivationContext, ExtensionContextEntry, UIElement } from '@fluxfile/api';

export async function activate(context: ExtensionActivationContext): Promise<void> {
  await fluxfile.i18n.mergeFromPath('locales');
}

export async function deactivate(): Promise<void> {}
```

When the extension runs code, point `package.json` `"main"` at your compiled file (for example `dist/index.js`), set `"type": "module"`, and build with `tsc` or your bundler. Manifest-only API extensions that only contribute themes can omit `"main"`. Commit build output if installs come from a Git tag archive without running a build on the client.

## i18n

Keep strings in `locales/*.json`, merge every locale from the extension root, and alias `fluxfile.i18n.extensionT` for extension-local keys:

```ts
const t = fluxfile.i18n.extensionT;
```

Call `await fluxfile.i18n.mergeFromPath('locales')` in `activate` before registering UI that uses `t`.

`fluxfile.i18n.formatMessage` is available when you need `{placeholder}` formatting outside the translator.

## Manifest schema

In extension `package.json`:

```json
{
  "$schema": "./node_modules/@fluxfile/api/manifest.schema.json"
}
```

Run `npm install` first so the local schema file exists.

The manifest `engines` object requires `fluxFileManager` (the compatible FluxFile version range). The legacy key `sigmaFileManager` is still accepted as a compatibility alias for one release cycle. The optional `extensionApi` field declares the required API package version range.

## Release

API package versions are independent from app releases and are published to npm as `@fluxfile/api`.

## Resources

**[Docs](https://github.com/sigma-hub/sfm-marketplace/wiki)** - documentation for extension development
