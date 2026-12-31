# ui-grid-dom

This browser target owns one retained grid per `DomGrid`. It builds independently of the existing `ui-grid-wasm` object bridge. The host supplies individual cell values, intent and browser measurements. Rust returns the complete grid frame for the current window.

## Build and verify

From the workspace root use Rust 1.101.0 with the wasm32-unknown-unknown target, wasm-pack 0.14.0, Binaryen 117 and Node 26. Set `WASM_OPT` if wasm-opt is outside PATH.

```sh
npm ci --prefix crates/ui-grid-dom/templates
npm run check --prefix crates/ui-grid-dom/templates
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
scripts/build-dom.sh
```

Edit the HTML files in `templates/`, then run `npm run build --prefix crates/ui-grid-dom/templates` and commit the regenerated Rust format strings alongside them. The Ornery Vite loader evaluates trusted template files once with named placeholders. Cargo embeds the results, so runtime rendering needs neither Node nor an expression evaluator. Use escaped values for text and attributes, validated numbers for CSS and only renderer-owned markup for child fragments.

## Browser API

The crate is private and produces browser assets only. This repository owns the Rust build. The companion npm repository packages the three files from `dist/ui-grid-dom` and pins their hashes in `projects/ui-grid-vanilla-wasm/vendor/manifest.json`. Compare the printed hashes before updating the pin. For direct testing, serve the generated files together and pass the binary URL explicitly.

```js
import init, { DomGrid } from './ui_grid_dom.js';
await init({ module_or_path: './renderer.wasm' });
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

The component methods in `src/components.rs` use the same four scalar arguments as `set`. They share the grid receiver and validate their own actions. The companion repository is [orneryd/ui-grid](https://github.com/orneryd/ui-grid). Its `openspec/changes/wasm-dom/design.md` lists operations, projection rules and supported features.

## Interaction tests

After updating the vendor files and manifest in the JavaScript repository, follow the browser setup in `projects/ui-grid-vanilla-wasm/README.md` and run `npm run test:vanilla-wasm` from that repository’s root. The suite exercises Chrome, Firefox and WebKit. It sends browser coordinates and measured widths to the header API, checks cancellation and keyboard resizing, and navigates to the final cell in one million rows. The physical scroll range is capped at 16 million CSS pixels so that Firefox can represent the spacer. Only the spacers are compressed.

## Interaction contract

The browser package supplies the shared UI Grid theme. Rust emits the header, filter strip, body, pager, control icons, state classes and dynamic geometry. Browser-owned templates project through slots. Rust never receives a DOM object or callback.

- Enable the header controls with the boolean actions `moving` and `pinning`. For `drop`, send the source column as the field and the target column as the value. Pinning preserves the user’s drag order for unpin and view restore.
- Send `beginEdit` or `cancelEdit` to the editor with a row ID, field and null. Only the active cell receives an input. Commit with `edit` and the edited string. The row becomes dirty when a value changes. Report persistence with the row action `rowState` and one of `dirty`, `saving`, `error` or `clean`.
- Call `row("paint", key, "", true)` on the starting row once a drag crosses rows. Pass `false` for each subsequent row. The first row sets the selection direction for the gesture. Revisiting a row preserves that direction.
- The row action `selectRange` takes the destination key and null. It uses the visible order starting at the selection anchor. `selectAll` takes a boolean and applies to the current page, including rows outside the mounted window.
- Use `npm run test:parity` in the companion JS checkout after building both browser packages to compare visible values, layout, styling and interactions.

`set("importCsv", "", "id", source)` appends CSV rows with unique keys from the indicated header. Fields match declared columns. Numeric and boolean values are parsed before any row is added. `csvSelected`, `csvSeparator` and `csvSuppress` configure the CSV output. Use the pager actions `infiniteUp`, `infiniteDown` and `loadThreshold` to enable edge requests. The frame's `data-load` value tells the host to request more rows. Send `dataLoaded` after handling the request to rearm it.

### Selection checkboxes and validation

Use `header("checkboxWidth", "", "", 30)` to add a leading checkbox column. Widths from 16 through 4096 are pixels. Zero removes the column. The reserved name `selectionRowHeaderCol` is never a data field while enabled. Bulk input and CSV keep their original column order. A data cell click moves focus, and the checkbox changes selection. Send `header("toggleAll", "", "", null)` for a header click or `row("checkKey", key, "selectionRowHeaderCol", null)` for a keyboard toggle. Use `row("select", key, "", true)` to select by key.

Length validators use UTF-16 code units to match JavaScript string length. Invalid cells expose a localized title and an accessible alert. The standalone build enables only the regex features used by the filter language. Run `cargo test -p ui-grid-core --no-default-features --locked` and `cargo test -p ui-grid-dom --locked` separately to exercise this configuration outside workspace feature unification.

### Hierarchies and details

Grouping retains the first appearance of each label in the sorted page, including nested groups. A group disclosure changes only that group's path. Tree rows indent by 10 pixels per parent and groups indent by 20 pixels per level after an initial 10 pixels. For details, supply native content under `slot="expandable-row-KEY"`. With no assigned content, the frame shows the escaped name or row key. Pass the clicked column to `tree` or `detail` to focus that cell, or leave the column empty for a programmatic toggle.
