# Changelog

## [Unreleased]

## [0.5.0] - 2026-12-16

### Changed

- **Breaking:** Support `autumn-web` 0.12. The plugin now needs `autumn-web`
  0.12. Apps on `autumn-web` 0.11 stay on 0.4.0.

## [0.4.0] - 2026-11-20

### Changed

- **Breaking:** Support `autumn-web` 0.11. The plugin now needs `autumn-web`
  0.11. Apps on `autumn-web` 0.10 stay on 0.3.0.

## [0.3.0] - 2026-11-06

### Changed

- **Breaking:** Support `autumn-web` 0.10. The plugin now needs `autumn-web`
  0.10 and Rust 1.97. Apps on `autumn-web` 0.9 stay on 0.2.0.

## [0.2.0] - 2026-10-31

### Changed

- Support `autumn-web` 0.9. The plugin now needs `autumn-web` 0.9.

### Added

- `SveltePlugin`: installs the island loader and app component bundles as
  Autumn `PluginAssets` (fingerprinted URLs, `immutable` cache, SRI). The
  plugin name includes the bundle namespaces, so a library crate and the app
  can each install one.
- `Island`: renders a Svelte island with JSON props, a mount strategy
  (`MountWhen::Load`, `Idle`, `Visible`), fallback content, `id` and
  `class`.
- `svelte_script()` and `svelte_bundle()`: `<script>` and `<link>` tags with
  SRI. `.mjs` files get `<script type="module">`.
- `PropsError` and `JsonKind`: the error when props are not a JSON object.
- `islands.js` loader: mounts and unmounts islands on htmx swaps and morphs,
  keeps the fallback, and sends DOM events for mount, unmount and error.
  Islands in a `data-svelte-ignore` element never mount. Islands stop at a
  nesting depth of 16.
- Reference Vite + Svelte 5 project (`frontend/`) and the `svelte_demo`
  example.
