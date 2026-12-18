# Yew 0.23.0, patched for perspective-fortis

This directory is the published `yew` 0.23.0 crate (crates.io), copied from
the cargo registry, with ONE file changed: `src/dom_bundle/subtree_root.rs`.
Yew is dual-licensed MIT OR Apache-2.0 (see `Cargo.toml`); it is used here
under the Apache-2.0 option, whose text is `LICENSE.md` at the repository
root. Copyright remains with the Yew authors. The published crate ships no
license file of its own, and `Cargo.lock`, `Cargo.toml.orig` and the registry
bookkeeping files were not copied. The workspace uses it through
`[patch.crates-io]` in the root `Cargo.toml`. Changes are marked
`[perspective-fortis]`.

## Why

Yew registers the app's event listeners on the app's host element and never
removes them ("this event handler is static"). Upstream, each listener closure
captured a strong `Rc<SubtreeData>`, and `SubtreeData` holds the host. A
destroyed app therefore kept its host alive forever. Yew assumes one app that
lives as long as the page; `<perspective-viewer>` creates one Yew app per
element (rooted at the element's shadow root), so every viewer ever created
stayed in memory after `await viewer.delete()`.

Measured in the Fortis app on 2026-12-18 (Chromium, after forced GC): creating
a `<perspective-viewer>` and deleting it, with nothing loaded, left the element
alive; the heap snapshot showed its ShadowRoot retained through the
wasm-bindgen object table. The same file is unchanged on Yew's `master` as of
that date, so upgrading Yew does not fix it.

## What changed

1. `SubtreeData::add_listener`: the closure captures a `Weak<SubtreeData>` and
   upgrades it on each event. While the app is alive the `SubtreeData` is kept
   by every mounted component and portal, so nothing changes; after `destroy`
   it drops and a late event is a no-op.
2. `EventListener::forget`: the closure is handed to the JS garbage collector
   (`into_js_value`) instead of being `forget()`-ed, so its Rust side is freed
   when the host is collected.

The other half of the same leak was in perspective-viewer itself (`Rc` cycles
through callbacks injected by the root component); see
`rust/perspective-viewer/src/rust/components/viewer.rs` (`destroy`) and
`presentation.rs` (`dispose`).

## What this does not cover

Known, pre-existing, and not exercised by the Fortis app today:

- a `getTable({wait: true})` / `getClient({wait: true})` still pending when
  `delete()` is called keeps the whole viewer alive;
- `Session::bind_table` registers an error callback on the `Client` that is
  never removed (a `Session` per bind stays referenced by a long-lived
  `Client`; no DOM is held);
- calling `remove()` without `delete()` still leaks, by upstream design.

`tools/scripts/lint_headers.mjs` ignores `rust/vendor/*`, so `lint`/`fix` do
not touch this directory.

## Updating Yew

Replace this directory with the new published crate and re-apply the two
changes above — or drop the patch if upstream fixes it.
