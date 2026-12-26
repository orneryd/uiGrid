# ui-grid-dom

This experimental browser target owns one retained grid per `DomGrid`. It builds independently of the existing `ui-grid-wasm` object bridge. The host supplies individual cell values, intent and browser measurements. Rust returns the complete grid frame for the current window.

## Build and verify

From the workspace root with wasm-pack, Node 22.12+ and the Rust wasm32-unknown-unknown target installed, run

```sh
npm ci --prefix crates/ui-grid-dom/templates
npm run check --prefix crates/ui-grid-dom/templates
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
wasm-pack build crates/ui-grid-dom --target web --out-dir ../../dist/ui-grid-dom --release
```

Edit the HTML files in `templates/`, then run `npm run build --prefix crates/ui-grid-dom/templates` and commit the regenerated Rust format strings alongside them. The Ornery Vite loader evaluates trusted template files once with named placeholders. Cargo embeds the results, so runtime rendering needs neither Node nor an expression evaluator. Use escaped values for text and attributes, validated numbers for CSS and only renderer-owned markup for child fragments.

## Browser API

Serve the JS and WASM artifacts together. Supply the initialized module to the vanilla package's `defineWasmGrid` or test it directly.

```js
import init, { DomGrid } from './ui_grid_dom.js';
await init();
const grid = new DomGrid();
try {
  grid.set('column', '', 'status', 'Status');
  grid.set('cell', 'a', 'status', 'Ready');
  grid.set('slot', '', 'status', true);
  const html = grid.render(0, 400);
  console.assert(html.includes('name="cell-status-a"'));
  console.assert(grid.render(0, 400) === '');
} finally {
  grid.free();
}
```

`set(operation, key, field, value)` accepts three strings and one string, finite number, boolean or null. Row keys are stable caller IDs. Unknown operations throw. Strings stay literal, including JSON-looking strings. Issue multiple writes before `render(scrollTop, clientHeight)`. A changed frame includes its own stylesheet and named slots. The empty string means the existing frame remains valid. `exportCsv()` returns data rows in the current displayed page, excluding group and detail items.

For bulk loading, declare columns first and optionally call `grid.set('reserve', '', '', count)`. Push a unique string key and then one primitive per column in original definition order with `grid.push(value)`. A complete row becomes visible atomically. Cancel a partial row with `grid.set('cancelRow', '', '', null)`. Use keyed writes to update existing rows.

The component methods in `src/components.rs` use the same four scalar arguments as `set`. They share the grid receiver and validate their own actions. The companion repository is [orneryd/ui-grid](https://github.com/orneryd/ui-grid). Its `openspec/changes/wasm-dom/design.md` lists operations, projection rules and rollout gates. Run its `npm run build:vanilla` followed by `npm run test:wasm-dom -- /absolute/path/to/dist/ui-grid-dom` with Chrome installed to exercise both sides.

## Interaction tests

Run `npm run test:browser -- /absolute/path/to/dist/ui-grid-dom` from the companion JavaScript repository after building both projects. The suite exercises Chrome, Firefox and WebKit. It sends browser coordinates and measured widths to the header API, checks cancellation and keyboard resizing, and navigates to the final cell in one million rows. The physical scroll range is capped at 16 million CSS pixels so that Firefox can represent the spacer. Only the spacers are compressed.
