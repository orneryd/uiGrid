# SolidJS Adapter for uiGrid

## Upstream Contribution & Implementation Guide

---

# 1. Tujuan

Tujuan project ini adalah membuat **SolidJS adapter resmi untuk `orneryd/uiGrid`** dan nantinya mengajukannya sebagai Pull Request ke repository upstream.

Repository:

```text
https://github.com/orneryd/uiGrid
```

Target akhirnya:

```text
uiGrid
│
├── Core
├── Vanilla / Web Component
├── Angular
├── React
└── SolidJS
```

Project ini tidak bertujuan membuat ulang grid engine menggunakan Solid.

Prinsip utama:

> Reuse uiGrid's existing core and Web Component architecture, and add SolidJS as a framework integration layer.

---

# 2. Target SolidJS

Implementation dibuat dengan pendekatan:

```text
SolidJS-first
```

Baseline development:

```text
solid-js 2.0.0-rc.4
```

Karena SolidJS masih Release Candidate saat dokumen ini dibuat, development dependency sebaiknya di-pin.

Contoh:

```json
{
  "peerDependencies": {
    "solid-js": ">=2.0.0-rc.4 <3"
  },
  "devDependencies": {
    "solid-js": "2.0.0-rc.4"
  }
}
```

Range final tetap sebaiknya didiskusikan dengan maintainer upstream.

---

# 3. Catatan Penting Mengenai Lifecycle SolidJS

SolidJS **masih memiliki `onMount`**.

Contoh:

```tsx
import {
  onCleanup,
  onMount,
} from "solid-js";
```

`onMount` digunakan untuk pekerjaan yang membutuhkan component/root sudah selesai melakukan initial render di client.

Contohnya:

```text
DOM refs
Web Components
browser APIs
event listeners
third-party DOM libraries
```

Untuk integration seperti `uiGrid`, `onMount` masih merupakan primitive yang tepat ketika grid perlu diinisialisasi setelah DOM tersedia.

Contoh:

```tsx
onMount(() => {
  // DOM tersedia di client.
  // initialize uiGrid
});
```

---

# 4. `onSettled` Bukan Pengganti `onMount`

SolidJS juga memiliki:

```ts
onSettled(...)
```

Tetapi tanggung jawabnya berbeda.

Secara konseptual:

```text
onMount
│
└── lifecycle / initial client render

onSettled
│
└── setelah pekerjaan async/action/transition settle
```

Jangan melakukan:

```tsx
onSettled(() => {
  initializeGrid();
});
```

hanya karena ingin menjalankan kode setelah component muncul.

Gunakan:

```tsx
onMount(() => {
  initializeGrid();
});
```

untuk initialization yang membutuhkan DOM.

---

# 5. Kapan Menggunakan `onSettled`

`onSettled` berguna ketika grid harus melakukan sesuatu setelah reactive async work selesai.

Contoh konseptual:

```tsx
onSettled(() => {
  gridApi.refresh();
});
```

Misalnya setelah:

```text
server mutation
async action
data refresh
optimistic update settlement
```

Tetapi jangan gunakan `onSettled` sebagai lifecycle hook untuk mounting Web Component.

---

# 6. Lifecycle Strategy untuk uiGrid Solid

Target lifecycle:

```text
Solid component created
        │
        ▼
SSR render
        │
        ▼
Client hydration/render
        │
        ▼
onMount
        │
        ▼
initialize <ui-grid-element>
        │
        ▼
register grid events
        │
        ▼
reactive updates
        │
        ▼
onCleanup
        │
        ▼
destroy grid
        │
        ▼
dispose renderer owners
```

Untuk async operation:

```text
async action
     │
     ▼
data processing
     │
     ▼
settled
     │
     ▼
onSettled
     │
     ▼
optional grid refresh
```

---

# 7. Upstream Contribution First

Sebelum membuat implementation besar, buka GitHub Issue pada upstream.

Flow:

```text
Study repository
       │
       ▼
Open proposal issue
       │
       ▼
Discuss architecture
       │
       ▼
Fork repository
       │
       ▼
Create branch
       │
       ▼
Implementation
       │
       ▼
Tests
       │
       ▼
Documentation
       │
       ▼
Pull Request
```

---

# 8. Proposed GitHub Issue

Judul:

```text
feat: add SolidJS adapter
```

atau:

```text
Proposal: SolidJS framework adapter
```

Suggested description:

```md
## Proposal

I'd like to contribute a SolidJS adapter for uiGrid.

The implementation would follow the existing framework architecture:

ui-grid-core
    ↓
ui-grid-vanilla
    ↓
SolidJS adapter

The goal is to keep the Solid adapter thin and reuse the existing
grid engine and Web Component implementation.

## Initial scope

- SolidJS support
- Solid `<UiGrid />` component
- existing `GridOptions` compatibility
- Grid API support
- reactive options/data synchronization
- lifecycle cleanup
- SolidStart/SSR compatibility
- tests
- documentation
- example/demo

## Follow-up scope

- Solid JSX cell renderers
- Solid JSX header renderers
- custom editors
- master/detail renderers

## Out of scope

- rewriting uiGrid core with Solid signals
- replacing the Web Component implementation
- changing React/Angular APIs
- introducing Solid-specific code into core

I'd be happy to align the package name, project structure,
build configuration and implementation strategy with the
maintainer's preference.
```

---

# 9. Target Architecture

```text
                    GridOptions
                        │
                        ▼
              ui-grid-core
                        │
                        ▼
              ui-grid-vanilla
                        │
                        ▼
              <ui-grid-element>
                        │
         ┌──────────────┼──────────────┐
         │              │              │
         ▼              ▼              ▼
      Angular          React         SolidJS
      Adapter          Adapter       Adapter
```

Solid adapter seharusnya tetap tipis.

Tanggung jawab Solid adapter:

```text
component lifecycle
reactivity bridge
template renderer bridge
event bridge
SSR integration
Solid JSX integration
```

---

# 10. Jangan Rewrite Core

Jangan membuat ulang:

```text
sorting
filtering
selection
grouping
pagination
virtualization
column management
state management
```

jika fitur tersebut sudah ada pada `uiGrid`.

Gunakan:

```text
SolidJS
   │
   ▼
Adapter
   │
   ▼
Existing GridOptions
   │
   ▼
Existing uiGrid Core
```

---

# 11. Preserve GridOptions

Untuk PR pertama, prioritaskan compatibility dengan API upstream.

Target:

```tsx
import { UiGrid } from "@ornery/ui-grid-solid";

import type {
  GridOptions,
} from "@ornery/ui-grid-core";

const options: GridOptions = {
  id: "users-grid",

  data: [
    {
      name: "Alice",
      role: "Engineer",
    },
    {
      name: "Bob",
      role: "Designer",
    },
  ],

  columnDefs: [
    {
      name: "name",
    },
    {
      name: "role",
    },
  ],
};

export default function App() {
  return (
    <UiGrid
      options={options}
    />
  );
}
```

Jangan langsung membuat API yang berbeda drastis.

---

# 12. Hindari Duplicate Types

Jangan langsung membuat:

```text
SolidGridOptions
SolidColumnDefinition
SolidGridApi
SolidGridState
```

jika upstream types sudah dapat digunakan.

Lebih baik:

```tsx
import type {
  GridOptions,
  GridApi,
} from "@ornery/ui-grid-core";
```

Solid-specific types hanya dibuat ketika memang diperlukan.

Contoh:

```ts
export interface UiGridProps {
  options: GridOptions;
  class?: string;
}
```

---

# 13. Fork Repository

Fork:

```text
orneryd/uiGrid
```

ke GitHub account Anda.

Clone:

```bash
git clone https://github.com/<username>/uiGrid.git

cd uiGrid
```

Tambahkan upstream:

```bash
git remote add upstream https://github.com/orneryd/uiGrid.git
```

Periksa:

```bash
git remote -v
```

Target:

```text
origin
  your fork

upstream
  orneryd/uiGrid
```

---

# 14. Sinkronisasi dengan Upstream

Sebelum mulai:

```bash
git checkout main

git fetch upstream

git rebase upstream/main
```

Kemudian buat branch:

```bash
git checkout -b feature/solid-adapter
```

Jangan development langsung di:

```text
main
```

---

# 15. Ikuti Package Manager Upstream

Walaupun project pribadi Anda biasanya menggunakan pnpm, kontribusi ke repository upstream harus mengikuti toolchain upstream.

Jangan mengubah:

```text
npm
↓
pnpm
```

hanya karena menambahkan Solid adapter.

Hindari commit:

```text
pnpm-lock.yaml
```

jika repository upstream menggunakan npm.

Prinsip:

> Upstream project conventions have priority over contributor preferences.

---

# 16. Pelajari Core

Cari tahu bagaimana:

```text
GridOptions
GridApi
column definitions
events
sorting
filtering
selection
pagination
virtualization
```

bekerja.

Tujuan:

```text
Solid integration
        ↓
menggunakan existing API
```

bukan:

```text
Solid integration
        ↓
membuat API paralel
```

---

# 17. Pelajari Vanilla Adapter

Ini bagian paling penting.

Pelajari:

```text
<ui-grid-element>

customElements registration

options assignment

DOM lifecycle

template projection

events

grid destruction
```

Cari public integration contract.

Solid adapter sebaiknya menggunakan public API sebanyak mungkin.

---

# 18. Pelajari React Adapter

React adapter dapat menjadi referensi untuk memahami framework integration.

Pelajari:

```text
component initialization
GridOptions passing
GridApi registration
portal rendering
custom renderer
cleanup
events
```

Tetapi jangan melakukan:

```text
React Hook
   ↓
cari "Solid hook yang sama"
```

Contoh:

```text
useEffect
   ≠
selalu createEffect
```

Pahami terlebih dahulu alasan effect tersebut digunakan.

---

# 19. Minimal Solid Component

MVP pertama:

```tsx
import {
  onCleanup,
  onMount,
} from "solid-js";

import type {
  GridOptions,
} from "@ornery/ui-grid-core";

export interface UiGridProps {
  options: GridOptions;
  class?: string;
}

export function UiGrid(
  props: UiGridProps,
) {
  let host!: HTMLDivElement;
  let gridElement:
    | HTMLElement
    | undefined;

  onMount(async () => {
    const gridModule = await import(
      "@ornery/ui-grid-vanilla"
    );

    // Register Web Component
    // menggunakan API upstream sebenarnya.

    gridElement =
      document.createElement(
        "ui-grid-element",
      );

    // Assign GridOptions sesuai
    // contract upstream sebenarnya.

    host.appendChild(gridElement);
  });

  onCleanup(() => {
    // Unsubscribe events.
    // Dispose Solid renderers.
    // Destroy grid instance.
    // Remove Web Component.

    gridElement?.remove();
  });

  return (
    <div
      ref={host}
      class={props.class}
    />
  );
}
```

Catatan:

> Nama method registration dan property harus mengikuti source code upstream. Jangan mengasumsikan API.

---

# 20. Kenapa `onMount` Tepat di Sini

Grid integration membutuhkan:

```ts
document.createElement(...)
```

dan kemungkinan:

```ts
customElements.define(...)
```

Itu membutuhkan browser environment.

Karena `onMount` hanya berjalan pada client setelah initial render, ia sesuai untuk pekerjaan seperti ini.

Flow:

```text
SSR
 │
 └── <div class="grid-host" />

Client
 │
 ▼
onMount
 │
 ▼
register Web Component
 │
 ▼
create grid
```

---

# 21. Jangan Gunakan `onSettled` untuk Initialization

Hindari:

```tsx
onSettled(async () => {
  const module = await import(
    "@ornery/ui-grid-vanilla"
  );

  initializeGrid();
});
```

jika tujuan sebenarnya hanya initialization component.

`onSettled` bukan lifecycle mounting API.

---

# 22. SSR Safety

Target SolidStart:

```text
Server
 │
 ▼
render host
 │
 ▼
send HTML
 │
 ▼
browser hydrate
 │
 ▼
onMount
 │
 ▼
initialize grid
```

Server tidak boleh membutuhkan:

```text
window
document
HTMLElement
customElements
```

sebelum client initialization.

---

# 23. Avoid Browser Side Effects at Module Scope

Hindari:

```tsx
import "@ornery/ui-grid-vanilla";
```

jika package tersebut langsung mengakses browser API saat import.

Lebih aman:

```tsx
onMount(async () => {
  await import(
    "@ornery/ui-grid-vanilla"
  );
});
```

Tetapi jika upstream package sudah SSR-safe, ikuti implementation/convention upstream.

---

# 24. SolidJS Reactivity

Solid menggunakan fine-grained reactivity.

Jangan copy props ke signal tanpa alasan.

Hindari:

```tsx
const [data, setData] =
  createSignal(props.options.data);

createEffect(() => {
  setData(props.options.data);
});
```

jika tidak diperlukan.

Target:

```text
Props
 │
 ▼
Grid bridge
 │
 ▼
uiGrid
```

bukan:

```text
Props
 │
 ▼
duplicate state
 │
 ▼
duplicate state
 │
 ▼
Grid
```

---

# 25. Reactive Options

Consumer dapat membuat:

```tsx
const [users, setUsers] =
  createSignal(initialUsers);

const options = () => ({
  id: "users",

  data: users(),

  columnDefs,
});
```

Kemudian:

```tsx
<UiGrid options={options()} />
```

Adapter harus mengevaluasi cara terbaik untuk memperbarui grid.

Prioritas:

```text
use upstream update API
```

dibanding:

```text
destroy grid
+
recreate grid
```

---

# 26. Jangan Recreate Grid pada Setiap Signal

Hindari:

```tsx
createEffect(() => {
  props.options;

  destroyGrid();
  initializeGrid();
});
```

Target:

```text
Signal changed
      │
      ▼
appropriate uiGrid API
      │
      ▼
update existing grid
```

---

# 27. SolidJS Effects

Gunakan `createEffect` hanya ketika memang membutuhkan reactive side effect.

Contoh konseptual:

```tsx
createEffect(() => {
  const data = props.options.data;

  gridApi?.setData(data);
});
```

Tetapi method sebenarnya harus mengikuti upstream API.

Jangan gunakan effect hanya untuk meniru React `useEffect`.

---

# 28. Async + onSettled

Jika nantinya ada action yang melakukan async update:

```text
update server
     │
     ▼
action
     │
     ▼
async work
     │
     ▼
settled
```

maka `onSettled` dapat menjadi relevan.

Contoh konseptual:

```tsx
onSettled(() => {
  gridApi?.refresh();
});
```

Tetapi ini hanya diperlukan jika refresh memang harus terjadi setelah async graph settle.

Dalam banyak kasus, reactivity Solid sudah cukup.

---

# 29. Grid API

Gunakan existing Grid API.

Target:

```tsx
let gridApi;

const options = {
  id: "users",

  data: users(),

  columnDefs,

  onRegisterApi(api) {
    gridApi = api;
  },
};
```

Jangan membuat wrapper API baru apabila tidak memberi manfaat framework-specific.

---

# 30. Solid JSX Renderer

Setelah basic adapter stabil, tambahkan custom Solid renderer.

Target:

```tsx
cellRenderer={({ value }) => (
  <span>
    {value}
  </span>
)}
```

Architecture:

```text
uiGrid Cell
    │
    ▼
Template bridge
    │
    ▼
Solid JSX
    │
    ▼
DOM
```

Ini kemungkinan bagian paling kompleks dari integration.

---

# 31. Solid Renderer Ownership

Setiap Solid renderer memiliki reactive owner.

Konsep:

```text
Grid creates cell
      │
      ▼
Solid renderer mounted
      │
      ▼
Solid owner
```

Ketika cell hilang:

```text
virtualization removes cell
          │
          ▼
renderer disposer
          │
          ▼
Solid owner disposed
          │
          ▼
effects cleaned
```

Ini wajib dijaga.

---

# 32. Jangan Membuat Root Tanpa Disposer

Hindari:

```tsx
createRoot(() => {
  // render cell
});
```

tanpa menyimpan disposer.

Konsep yang benar:

```tsx
let disposeRenderer:
  | (() => void)
  | undefined;

createRoot((dispose) => {
  disposeRenderer = dispose;

  // mount renderer
});
```

Ketika cell dihancurkan:

```tsx
disposeRenderer?.();
```

Implementation sebenarnya harus mengikuti renderer API SolidJS dan template lifecycle upstream.

---

# 33. Preserve Solid Context

Idealnya custom renderer dapat mengakses:

```text
Theme context
i18n
application context
router context
Kobalte context
```

Contoh:

```tsx
<AppProvider>
  <UiGrid options={options()} />
</AppProvider>
```

Cell:

```tsx
cellRenderer={() => (
  <StatusBadge />
)}
```

Jika diperlukan, evaluasi:

```ts
getOwner
runWithOwner
```

Tetapi jangan menggunakannya tanpa lifecycle tests.

---

# 34. Virtualization

Contoh dataset:

```text
100,000 rows
```

tidak boleh menghasilkan:

```text
100,000 Solid roots
```

Target:

```text
100,000 rows
      │
      ▼
uiGrid virtualization
      │
      ▼
visible rows only
      │
      ▼
Solid renderers
```

Saat scroll:

```text
old cell
 │
 ▼
dispose

new cell
 │
 ▼
create renderer
```

---

# 35. Memory Leak Test

Test:

```text
load grid
↓
100,000 rows
↓
scroll repeatedly
↓
replace data
↓
destroy component
↓
navigate back
↓
repeat
```

Pastikan:

```text
DOM nodes
Solid owners
effects
subscriptions
event listeners
```

tidak terus bertambah.

---

# 36. Custom Header Renderer

Follow-up target:

```tsx
headerRenderer={() => (
  <div>
    Status
    <InfoIcon />
  </div>
)}
```

Lifecycle header renderer harus mengikuti aturan ownership yang sama.

---

# 37. Custom Editor

Follow-up:

```tsx
cellEditor={(props) => (
  <RoleSelect
    value={props.value}
    onChange={props.setValue}
  />
)}
```

Grid tetap mengatur editing behavior.

Solid hanya merender UI editor.

---

# 38. Master / Detail

Target:

```tsx
detailRenderer={({ row }) => (
  <UserDetail
    user={row}
  />
)}
```

Detail renderer juga harus memiliki disposer.

---

# 39. Core Harus Tetap Framework-neutral

Jika Solid membutuhkan tambahan API di core, desain:

```text
generic renderer lifecycle
```

bukan:

```text
Solid renderer lifecycle
```

Contoh ideal:

```ts
interface TemplatePortal {
  mount(): void;
  update(): void;
  destroy(): void;
}
```

Hindari:

```ts
if (framework === "solid") {
  ...
}
```

di core.

---

# 40. First PR Scope

PR pertama sebaiknya focused.

Target:

```text
Solid package
+
UiGrid wrapper
+
GridOptions
+
GridApi
+
lifecycle
+
SSR safety
+
basic reactivity
+
tests
+
documentation
```

Jangan sekaligus:

```text
core refactor
React refactor
Angular refactor
new virtualization
new filtering
new grid API
```

---

# 41. Recommended PR Sequence

## PR 1 — Basic Solid Adapter

```text
SolidJS package
UiGrid
GridOptions
GridApi
SSR
lifecycle
tests
docs
```

## PR 2 — Solid Cell Renderer

```text
Solid JSX cells
ownership
cleanup
virtualization tests
```

## PR 3 — Advanced Templates

```text
header renderer
editor
detail renderer
```

Dengan demikian maintainer lebih mudah melakukan review.

---

# 42. Testing

Ikuti testing stack upstream.

Tambahkan test minimal:

```text
renders grid
passes GridOptions
registers GridApi
renders data
reactive data changes
component cleanup
SSR import
```

Solid-specific:

```text
owner disposal
renderer disposal
context propagation
virtualized cell cleanup
```

---

# 43. Existing Framework Regression Test

PR Solid tidak boleh merusak:

```text
React
Angular
Vanilla
Core
```

Sebelum PR:

```text
✓ existing tests pass
✓ Solid tests pass
✓ production build passes
✓ React build unaffected
✓ Angular build unaffected
✓ Vanilla build unaffected
```

---

# 44. Documentation Example

Target README:

```tsx
import {
  UiGrid,
} from "@ornery/ui-grid-solid";

import type {
  GridOptions,
} from "@ornery/ui-grid-core";

const options: GridOptions = {
  id: "solid-demo",

  data: [
    {
      name: "Alice",
      role: "Engineer",
    },
  ],

  columnDefs: [
    {
      name: "name",
    },
    {
      name: "role",
    },
  ],
};

export default function App() {
  return (
    <UiGrid
      options={options}
    />
  );
}
```

---

# 45. Commit Strategy

Contoh:

```text
feat(solid): add SolidJS grid wrapper

feat(solid): support reactive grid options

test(solid): add lifecycle tests

docs(solid): document SolidJS integration
```

Jika renderer masuk PR terpisah:

```text
feat(solid): add Solid JSX cell renderer

test(solid): verify renderer disposal
```

---

# 46. Sync Sebelum PR

Sebelum push final:

```bash
git fetch upstream

git rebase upstream/main
```

Push:

```bash
git push origin feature/solid-adapter
```

Jika sebelumnya sudah push lalu melakukan rebase:

```bash
git push --force-with-lease
```

Jangan gunakan:

```bash
git push --force
```

jika tidak perlu.

---

# 47. Suggested PR Title

```text
feat: add SolidJS adapter
```

Description:

```md
## Summary

Adds a SolidJS adapter for uiGrid using the existing
core and vanilla Web Component architecture.

The Solid integration is intentionally implemented as a
thin framework adapter and does not introduce a separate
grid engine.

## Includes

- SolidJS `UiGrid` component
- existing `GridOptions` compatibility
- Grid API registration
- Solid lifecycle integration
- reactive option/data synchronization
- SSR-safe initialization
- tests
- documentation

## Architecture

SolidJS
    ↓
ui-grid-solid
    ↓
ui-grid-vanilla
    ↓
ui-grid-core

## Testing

- [ ] Existing tests pass
- [ ] Solid adapter tests pass
- [ ] Production build passes
- [ ] SSR verified
- [ ] Lifecycle cleanup verified
- [ ] Existing React adapter unaffected
- [ ] Existing Angular adapter unaffected

## Related

Closes #<issue-number>
```

---

# 48. SolidJS Lifecycle Checklist

Gunakan:

```text
onMount
```

untuk:

```text
DOM initialization
browser-only initialization
Web Component creation
third-party DOM integration
```

Gunakan:

```text
onCleanup
```

untuk:

```text
grid destruction
event unsubscribe
renderer disposal
DOM cleanup
```

Gunakan:

```text
createEffect
```

untuk:

```text
reactive synchronization
```

jika memang side effect dibutuhkan.

Gunakan:

```text
onSettled
```

untuk:

```text
post-async/action settlement work
```

jika memang ada kebutuhan async settlement.

Jangan memperlakukan:

```text
onSettled
```

sebagai pengganti:

```text
onMount
```

---

# 49. SolidJS Mental Model

Untuk project ini:

```text
Component initialization
        │
        ▼
onMount

Reactive updates
        │
        ▼
Solid reactive graph
        │
        └── createEffect jika side effect diperlukan

Async work settled
        │
        ▼
onSettled jika diperlukan

Component destruction
        │
        ▼
onCleanup
```

---

# 50. Definition of Done — Initial PR

PR dianggap siap ketika:

```text
✓ issue upstream sudah dibuka

✓ architecture sudah didiskusikan

✓ SolidJS digunakan

✓ existing GridOptions digunakan

✓ existing GridApi digunakan

✓ Web Component/core direuse

✓ initialization menggunakan lifecycle Solid yang benar

✓ onMount digunakan untuk DOM initialization bila diperlukan

✓ onSettled hanya digunakan untuk async settlement bila diperlukan

✓ SSR safe

✓ reactive updates bekerja

✓ cleanup bekerja

✓ tidak ada unnecessary grid recreation

✓ tests pass

✓ existing framework adapters tidak rusak

✓ documentation tersedia

✓ PR focused
```

---

# 51. Definition of Done — Solid Renderer

Renderer dianggap production-ready ketika:

```text
✓ Solid JSX dapat dirender dalam cell

✓ reactive context bekerja

✓ renderer dapat menerima row/value updates

✓ virtualization tidak membuat memory leak

✓ removed cells dispose Solid owner

✓ header renderer mengikuti lifecycle yang sama

✓ detail renderer mengikuti lifecycle yang sama

✓ editor mengikuti lifecycle yang sama

✓ component destruction membersihkan seluruh renderer
```

---

# 52. Final Architecture

```text
                     Application
                          │
                          ▼
               ┌───────────────────┐
               │    SolidJS      │
               │                   │
               │ createSignal      │
               │ createMemo        │
               │ createEffect      │
               │ onMount           │
               │ onSettled         │
               │ onCleanup         │
               └─────────┬─────────┘
                         │
                         ▼
               ┌───────────────────┐
               │  ui-grid-solid    │
               │                   │
               │ UiGrid            │
               │ lifecycle bridge  │
               │ reactive bridge   │
               │ renderer bridge   │
               │ event bridge      │
               └─────────┬─────────┘
                         │
                         ▼
               ┌───────────────────┐
               │ uiGrid Vanilla    │
               │                   │
               │ Web Component     │
               │ DOM renderer      │
               └─────────┬─────────┘
                         │
                         ▼
               ┌───────────────────┐
               │    uiGrid Core    │
               │                   │
               │ sorting           │
               │ filtering         │
               │ selection         │
               │ grouping          │
               │ pagination        │
               │ virtualization    │
               └───────────────────┘
```

---

# 53. Urutan Implementasi

Kerjakan:

```text
1. Open upstream issue
        ↓
2. Fork repository
        ↓
3. Study Core
        ↓
4. Study Vanilla adapter
        ↓
5. Study React adapter
        ↓
6. Add Solid package
        ↓
7. Basic <UiGrid />
        ↓
8. onMount initialization
        ↓
9. onCleanup destruction
        ↓
10. GridOptions
        ↓
11. GridApi
        ↓
12. Reactive synchronization
        ↓
13. SSR tests
        ↓
14. Unit tests
        ↓
15. Documentation
        ↓
16. Initial PR
        ↓
17. Solid JSX renderer
        ↓
18. Ownership/disposal
        ↓
19. Advanced renderer PRs
```

---

# 54. Prinsip Akhir

Selama development selalu gunakan prinsip:

> **SolidJS owns framework reactivity and component lifecycle. uiGrid owns grid behavior. The Solid adapter bridges both without duplicating their responsibilities.**

Pembagian:

```text
SolidJS
│
├── lifecycle
├── reactivity
├── JSX
├── context
└── application state


uiGrid
│
├── rows
├── columns
├── sorting
├── filtering
├── grouping
├── selection
└── virtualization


ui-grid-solid
│
└── bridge
```

Tujuan akhirnya:

```text
uiGrid
├── Angular
├── React
├── SolidJS
└── Web Components
```

sehingga SolidJS menjadi **first-class framework integration** di ecosystem resmi uiGrid.
