# Draft Kontribusi Adapter SolidJS

## Draft issue

**Judul:** Add an official SolidJS adapter

Saya mengusulkan package `@ornery/ui-grid-solid` yang membungkus
`<ui-grid-element>` untuk SolidJS. Adapter mempertahankan engine dan renderer
vanilla yang sudah ada, lalu menyediakan lifecycle reaktif, Grid API, renderer
JSX untuk cell/header/detail, serta custom cell editor di dalam package Solid.

Implementasi mencakup entry browser/server, SSR dan hydration, cleanup owner
Solid, error isolation, virtualisasi 100.000 row, contoh SolidStart, pengujian
consumer tarball, dan workflow CI/publish khusus package. Tidak ada perubahan
source pada core, vanilla, React, atau Angular yang diperlukan.

Hal yang perlu disepakati dengan maintainer:

- nama package dan rentang peer dependency SolidJS;
- apakah cell, header, detail, dan editor dikirim dalam satu PR atau beberapa PR;
- posisi adapter dalam CI, version sync, dan urutan release monorepo;
- versi awal package dan kepemilikan token publish npm.

## Draft pull request

**Judul:** feat(solid): add SolidJS adapter

Menambahkan `@ornery/ui-grid-solid` sebagai adapter SolidJS untuk renderer
vanilla uiGrid. `UiGrid` menyinkronkan options tanpa mengganti elemen, meneruskan
Grid API, aman untuk SSR/hydration, dan membersihkan seluruh root serta
subscription saat unmount.

Adapter menyediakan renderer JSX reaktif untuk cell, header, dan expandable
detail, serta custom cell editor dengan focus, commit/cancel, keyboard, blur,
validation, dan error recovery. Contoh demo memakai 100.000 row, dan contoh
SolidStart mengunci JSX runtime ke `@solidjs/web` agar `UiGrid` dikenali sebagai
komponen Solid oleh TypeScript.

Validasi:

- Solid: 27 tes integrasi; SSR, hydration, package consumer, dan example
  typecheck lulus;
- core: 41 file / 273 tes lulus;
- vanilla: 150 tes lulus;
- React: 19 tes lulus;
- Angular: 4 file / 48 tes lulus;
- Rust: 69 tes workspace dan seluruh doc-test lulus;
- `cargo fmt`, Clippy `-D warnings`, target WASM, WASM bundler/web release, dan
  production build lulus.

Pemeriksaan browser manual untuk scroll dan heap snapshot masih perlu dilakukan
ketika runtime browser tersedia. Harness stress dan metrik disposal sudah ada di
route demo `?stress`.
