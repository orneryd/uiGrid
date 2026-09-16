# SolidJS Adapter — Alur Kerja dan Progres

Terakhir diperbarui: 11 September 2026.

Dokumen ini mencatat progres implementasi lokal berdasarkan
[rencana kontribusi](<SolidJS Adapter Contribution Plan for uiGrid.md>).
Status selesai berarti kode atau pemeriksaan sudah dilakukan di workspace;
bukan berarti sudah diterima upstream atau dipublikasikan ke npm.

## 1. Tujuan dan arsitektur

Membuat `@ornery/ui-grid-solid` sebagai integrasi SolidJS yang memakai
renderer vanilla dan engine core yang sudah ada.

```text
Aplikasi SolidJS
        ↓
UiGrid: lifecycle, reactive props, Grid API
        ↓
Bridge renderer JSX: context, slot, disposal
        ↓
<ui-grid-element>: renderer DOM dan interaksi
        ↓
ui-grid-core: pengolahan data dan perilaku grid
```

Sorting, filtering, grouping, selection, pagination, dan virtualisasi tidak
perlu diimplementasikan ulang di adapter Solid.

## 2. Ringkasan status

| Tahap | Status | Hasil / pekerjaan tersisa |
| --- | --- | --- |
| Memahami repo dan rencana kontribusi | Selesai untuk kebutuhan adapter | Kontrak options, API, lifecycle dan slot vanilla sudah ditelaah |
| Proposal dan diskusi upstream | Belum diverifikasi | Belum ada issue atau persetujuan maintainer yang dicatat dalam pekerjaan ini |
| Adapter dasar | Selesai lokal | Komponen, options reaktif, API, cleanup, SSR |
| Cell renderer JSX | Implementasi dan validasi otomatis selesai | Context, pembaruan nilai, state lokal, error isolation, benchmark, disposal, dan virtualisasi 100.000 row |
| Header renderer JSX | Selesai lokal | Context reaktif, sorting, perpindahan/visibility kolom, error isolation dan cleanup |
| Detail renderer JSX | Selesai lokal | Context reaktif, expand/collapse, tinggi detail, virtualisasi, error isolation dan cleanup |
| Custom editor JSX | Selesai lokal | Bridge khusus Solid, focus, value, commit/cancel, keyboard, blur, validation dan cleanup |
| SSR, hydration dan packaging | Selesai lokal | Entry server/browser, hydration, update, unmount, tarball consumer dan peer SolidJS sudah diverifikasi |
| Validasi integrasi menyeluruh | Selesai untuk pemeriksaan otomatis | Core, vanilla, React, Angular, Solid, Rust, WASM, production build, dan package consumer lulus; pemeriksaan browser manual Tahap 1 tetap menunggu runtime |
| Dokumentasi dan demo | Tersedia | Wrapper, seluruh renderer JSX dan contoh route SolidStart v2 sudah tersedia |
| PR dan publikasi | Belum dikerjakan | Belum ada push, PR atau publikasi dari pekerjaan ini |

## 3. Pekerjaan yang sudah selesai

### A. Package dan adapter dasar

- [x] Membuat package `projects/ui-grid-solid`.
- [x] Memakai development dependency `solid-js` dan `@solidjs/web` versi `2.0.0-rc.4`.
- [x] Menambahkan komponen `UiGrid` dengan existing `GridOptions` dan `UiGridApi`.
- [x] Meneruskan callback API dari props dan `options.onRegisterApi`.
- [x] Memperbarui options/data pada elemen yang sama.
- [x] Menjaga interactive sorting saat data diperbarui, diverifikasi dengan tes.
- [x] Membatasi import vanilla ke client untuk menghindari akses DOM saat SSR.
- [x] Mencegah mount terlambat setelah komponen dilepas.
- [x] Membersihkan elemen saat unmount dan menangani kegagalan inisialisasi.
- [x] Menambahkan build ESM client/server dan deklarasi TypeScript.
- [x] Menambahkan script root `build:solid`, `test:solid`, dan `start:solid`.
- [x] Menambahkan build script lintas platform dan integrasi sinkronisasi versi.

**Koreksi terhadap rencana awal:** paket `solid-js@2.0.0-rc.4` yang diperiksa
tidak mengekspor `onMount`. Implementasi memakai `createEffect` dua argumen
dengan dependency konstan untuk inisialisasi client, serta effect terpisah
untuk sinkronisasi options. `onSettled` tidak dipakai sebagai mount hook.

### B. Cell renderer JSX

- [x] Menambahkan prop `cellRenderers`, dipetakan berdasarkan nama kolom.
- [x] Memakai `setFrameworkRenderedSlots()` dan event `cellSlotsChanged`.
- [x] Merender JSX ke light-DOM wrapper dengan atribut slot.
- [x] Mempertahankan context Solid melalui owner komponen grid.
- [x] Menyediakan getter reaktif untuk `value`, `$implicit`, `row`, `column`, dan `rowIndex`.
- [x] Mempertahankan state lokal cell saat nilai berubah dan slot tetap terpasang.
- [x] Mengikuti event `rowsVisibleChanged` untuk memperbarui context.
- [x] Mengganti renderer tanpa mengonfigurasi ulang slot ketika struktur kolom tetap sama.
- [x] Membersihkan renderer saat cell dihapus, difilter atau keluar dari virtualisasi.
- [x] Membersihkan root renderer dan subscription bridge saat grid dilepas.
- [x] Mengisolasi error renderer dan melaporkannya melalui `onError`.
- [x] Memulihkan cell yang gagal pada pembaruan options berikutnya.
- [x] Membungkus benchmark agar hasil dan event menunggu pekerjaan bridge Solid.
- [x] Memperbarui README dan demo dengan contoh cell JSX interaktif.

### C. Header renderer JSX

- [x] Menambahkan prop `headerRenderers`, dipetakan berdasarkan nama kolom.
- [x] Memakai event `headerSlotsChanged` dan slot header dari renderer vanilla.
- [x] Menyediakan getter reaktif untuk `value`, `$implicit`, dan `column`.
- [x] Mempertahankan state lokal ketika judul atau definisi kolom diperbarui.
- [x] Menjalankan siklus sorting naik, turun, dan netral saat header diklik.
- [x] Mendukung `event.preventDefault()` untuk kontrol interaktif yang tidak memicu sorting.
- [x] Menjaga slot tetap sejajar setelah `api.core.moveColumn()`.
- [x] Membersihkan root ketika kolom disembunyikan, dihapus, atau grid dilepas.
- [x] Mengisolasi error renderer melalui `onError` dan memulihkannya pada update berikutnya.
- [x] Menambahkan contoh penggunaan ke demo dan README.

### D. Detail / expandable row renderer JSX

- [x] Menambahkan prop tunggal `detailRenderer` sesuai rencana kontribusi.
- [x] Memakai `expandableRowSlotsChanged` dan slot detail renderer vanilla.
- [x] Menyediakan getter reaktif untuk `row`, `$implicit`, `rowIndex`, dan `expanded`.
- [x] Mempertahankan state lokal selama detail yang sama tetap terpasang.
- [x] Mengikuti pembaruan data dan perubahan index setelah sorting.
- [x] Mengikuti `expandableRowHeight` yang dihitung engine grid.
- [x] Membersihkan root saat collapse, keluar dari virtualisasi, atau grid dilepas.
- [x] Mengisolasi error melalui `onError` dan memulihkannya pada update berikutnya.
- [x] Menambahkan contoh penggunaan ke demo dan README.

### E. Custom editor JSX

- [x] Mengaudit lifecycle editing dan memastikan editor vanilla sebelumnya belum menyediakan slot framework.
- [x] Menambahkan kontrak context editor di package Solid tanpa mengubah core atau vanilla.
- [x] Menambahkan prop `cellEditors`, dipetakan berdasarkan nama kolom.
- [x] Menyediakan context reaktif untuk value, row, column, rowIndex, setValue, commit, dan cancel.
- [x] Memfokuskan kontrol form saat sesi edit dimulai.
- [x] Menghubungkan Enter ke commit, Escape ke cancel, dan blur ke commit.
- [x] Mempertahankan parsing nilai, event editing dan validasi di engine grid.
- [x] Membersihkan root editor saat commit, cancel, atau grid dilepas.
- [x] Mengisolasi error editor melalui `onError` dan memulihkannya pada update berikutnya.
- [x] Menambahkan contoh select editor ke demo dan README.

### F. Validasi yang sudah dilakukan

| Pemeriksaan | Hasil tercatat | Batas cakupan |
| --- | --- | --- |
| Tes integrasi Solid | 27 tes lulus | Menggunakan happy-dom; termasuk renderer cell/header/detail/editor, keyboard, validation, error recovery, sorting, benchmark dan virtualisasi |
| Tes SSR | 1 tes lulus | Server entry tanpa browser globals; renderer cell, header, detail dan editor tidak dijalankan |
| Tes hydration | 1 tes lulus | Markup build server di-hydrate oleh build browser, diperbarui, lalu dilepas seperti navigasi route tanpa mismatch |
| Build Solid | Client, server, dan deklarasi tipe lulus | Entry kondisional browser/server dipakai dalam tes SSR dan hydration |
| Scroll virtualisasi otomatis | Lulus pada 100.000 row | Memeriksa batas renderer hidup, DOM slot dan disposal di happy-dom |
| Scroll dan heap browser nyata | Terblokir oleh lingkungan | Browser runtime diperiksa dua kali dan tidak menemukan browser yang tersedia |
| Tes vanilla | 150 tes lulus | Source vanilla tidak diubah oleh adapter Solid |
| Tes React | 19 tes lulus | Dijalankan ulang setelah perbaikan notifikasi refresh untuk bridge cell |
| Pemeriksaan isi package | Dry-run lulus, 16 file | Tarball berisi client/server build, deklarasi tipe, README dan seluruh source export |
| Consumer tarball terpisah | Lulus | Instalasi tarball, TypeScript strict, kompilasi JSX Vite dan resolusi peer SolidJS diverifikasi |
| Seluruh tes core | 41 file / 273 tes lulus | Dijalankan serial setelah dua tes parity terkena timeout pada eksekusi paralel awal; tidak ada kegagalan assertion |
| Tes Angular | 4 file / 48 tes lulus | Build test dan seluruh suite Angular lulus |
| Tes Rust | 69 tes lulus | `cargo test --workspace`; seluruh doc-test juga lulus |
| Pemeriksaan Rust | Lulus | `cargo fmt --all --check`, Clippy seluruh target/feature dengan `-D warnings`, dan check target `wasm32-unknown-unknown` |
| Artefak WASM | Lulus | `wasm-pack` 0.15.0 menghasilkan target bundler dan web release |
| Full production build | Lulus | Core, vanilla, React, Solid, WASM dan Angular production berhasil dibangun; Angular hanya memberi warning CommonJS React |

Dua puluh tujuh tes integrasi Solid mencakup render/API, pembaruan data/class,
cancel mount, persistensi sorting, kegagalan inisialisasi, context/state cell,
penggantian renderer, filter berulang, scroll virtualisasi, custom identity dan
nested field melalui API refresh/sorting, perubahan context/visibility kolom,
isolasi beberapa grid dan unmount berulang, perpindahan urutan kolom melalui
API, error renderer pada render awal dan pembaruan reaktif, serta benchmark
yang menunggu pekerjaan bridge Solid. Empat tes header mencakup context dan
state lokal reaktif, sorting serta pencegahannya, perpindahan/visibility kolom,
cleanup, error isolation, dan pemulihan.
Empat tes detail mencakup expand/collapse, state dan context reaktif, tinggi
detail, perubahan index setelah sorting, virtualisasi dan cleanup, serta error
isolation dan pemulihan.
Empat tes editor mencakup focus dan commit melalui Enter, cancel melalui Escape,
select editor, blur commit, validasi existing, event editing, pembaruan data,
cleanup, error isolation dan pemulihan.

Tes hydration memakai HTML yang benar-benar dihasilkan `dist/server.js`, lalu
memuat `dist/index.js` dengan kondisi browser. Host SSR dipakai ulang, data
`Alice` diperbarui menjadi `Bob`, dan disposal simulasi navigasi menghapus elemen
grid tanpa pesan hydration mismatch. Tes package memasang tarball ke consumer
sementara, menjalankan TypeScript strict dan build JSX Vite, lalu membersihkannya.

Demo utama sekarang memuat 100.000 row secara default dengan tiga kolom dan
virtualisasi aktif. Route `?stress` tetap menyediakan atribut metrik
`data-live-renderers`, `data-peak-renderers`, dan `data-disposed-renderers`
untuk pemeriksaan browser dan heap profiling.

**Perbaikan dari validasi lanjutan:** sebelumnya `api.core.refresh()` pada
data yang dimutasi tidak memperbarui JSX cell karena identitas slot tidak
berubah. Adapter Solid kini membungkus operasi mutasi pada Grid API dan
menyegarkan context renderer setelah operasi selesai. Solusi ini tetap berada
di package Solid dan tidak memerlukan perubahan pada vanilla atau core.

## 4. Urutan pekerjaan berikutnya

### Tahap 1 — Perkuat validasi cell renderer

- [x] Uji custom `rowIdentity`, nested field dan urutan/index row setelah sorting.
- [x] Uji perubahan context kolom serta hide/show dan penghapusan kolom.
- [x] Uji perpindahan urutan kolom melalui API.
- [x] Uji pembaruan nested field melalui `api.core.refresh()` selain melalui props.
- [x] Uji error di renderer, termasuk error setelah inisialisasi selesai dan pemulihan.
- [x] Uji beberapa grid dalam satu halaman dan mount/unmount berulang.
- [x] Uji otomatis scroll virtualisasi dengan 100.000 row dan pastikan jumlah renderer/DOM tetap terbatas.
- [ ] Uji scroll pada browser nyata dengan 100.000 row — server demo berhasil dijalankan, tetapi pemeriksaan runtime terbaru tetap mengembalikan daftar browser kosong.
- [ ] Lakukan heap profiling browser untuk DOM, owner dan subscription yang tertahan — harness metrik sudah tersedia, tetapi pengambilan heap snapshot membutuhkan browser runtime.
- [x] Periksa benchmark agar penyelesaian dan event mencakup pekerjaan renderer Solid.

Kriteria otomatis sudah terpenuhi: pembaruan dan cleanup tetap benar pada
berbagai jalur perubahan grid. Tahap 1 baru dapat ditutup sepenuhnya setelah
dua pemeriksaan browser manual di atas dilakukan.

### Tahap 2 — Header renderer JSX

- [x] Pelajari kontrak header slot dan context vanilla.
- [x] Tentukan API `headerRenderers` yang konsisten dengan `cellRenderers`.
- [x] Implementasikan mount, update dan disposal renderer header.
- [x] Pastikan interaksi sorting dan pengaturan kolom tetap berfungsi.
- [x] Tambahkan tes perubahan judul, perpindahan/visibility kolom dan cleanup.
- [x] Tambahkan contoh penggunaan ke demo dan README.

Tahap 2 selesai lokal. Header kustom menggantikan isi header vanilla sehingga
kontrol tambahan perlu dirender oleh aplikasi. Sorting klik dan perpindahan
kolom melalui Grid API sudah diverifikasi tanpa perubahan pada vanilla/core.

### Tahap 3 — Detail / expandable row renderer

- [x] Pelajari event expandable row dan context yang tersedia.
- [x] Tentukan API renderer detail sebagai prop `detailRenderer`.
- [x] Implementasikan context reaktif dan lifecycle expand/collapse.
- [x] Uji perubahan data, tinggi detail, virtualisasi dan cleanup.
- [x] Tambahkan contoh detail ke demo dan dokumentasi.

Tahap 3 selesai lokal. Renderer memakai API expandable dan perhitungan tinggi
yang sudah ada, sehingga tidak memerlukan perubahan pada vanilla atau core.

### Tahap 4 — Custom editor JSX

- [x] Audit kontrak editor publik vanilla; editor tidak memakai cell slot biasa.
- [x] Tentukan context editor untuk value, row, column, rowIndex, setValue, commit dan cancel.
- [x] Hubungkan editor ke lifecycle editing grid yang sudah ada.
- [x] Uji keyboard, focus, commit, cancel, validasi dan disposal.
- [x] Implementasikan bridge editor di package Solid melalui event editing dan Grid API publik.
- [x] Tambahkan contoh editor ke demo dan dokumentasi.

Tahap 4 selesai lokal. Seluruh integrasi editor berada di package Solid. Bridge
mengikuti event editing publik, memakai input editor vanilla sebagai jalur nilai,
dan menampilkan kontrol Solid di atas cell aktif. Core, vanilla, React, dan
Angular tidak diubah untuk kebutuhan adapter ini.

Tahap header, detail, dan editor dapat menjadi PR terpisah agar lebih mudah direview.

### Tahap 5 — SSR, hydration dan packaging

- [x] Buat contoh route integrasi SolidStart v2 untuk update data dan navigasi/unmount.
- [x] Uji server render → hydration → update → navigasi/unmount.
- [x] Pastikan tidak ada hydration mismatch dan akses DOM pada server.
- [x] Ulangi `npm pack --dry-run` setelah perubahan source exports.
- [x] Uji instalasi tarball pada consumer terpisah, termasuk TypeScript strict dan kompilasi JSX Vite.
- [x] Verifikasi peer `solid-js` dan `@solidjs/web` `>=2.0.0-rc.4 <3` terhadap RC yang dipakai serta SolidJS stabil.

Tahap 5 selesai lokal. Contoh berada di `examples/solid-start` dan mengikuti
route file SolidStart v2. Pengujian hydration dijalankan pada build produksi agar
tidak dipengaruhi transform hot-reload Vitest. Tarball consumer dibuat dan
dipasang ulang pada direktori sementara setiap kali `test:package` dijalankan.

### Tahap 6 — Regresi dan kontribusi upstream

- [x] Siapkan `wasm-pack` dan artefak WASM bundler/web release yang diperlukan.
- [x] Jalankan seluruh tes core, vanilla, React, Angular, Solid dan Rust.
- [x] Jalankan production build, format Rust, Clippy dan pemeriksaan target WASM.
- [x] Tambahkan CI khusus Solid dan alur publish manual yang memverifikasi dependency internal.
- [x] Siapkan draft proposal issue dan deskripsi PR berdasarkan implementasi serta hasil validasi terakhir.
- [ ] Diskusikan scope/API dan alur release dengan maintainer.
- [ ] Siapkan fork/branch kontribusi dan sinkronkan dengan upstream; workspace saat ini berada pada `main` dengan satu remote `origin` menuju repo upstream.
- [x] Review scope diff: source fitur hanya berada di `projects/ui-grid-solid`; tidak ada source core, vanilla, React atau Angular yang dimodifikasi.
- [ ] Ajukan PR setelah ada instruksi untuk melakukan tindakan di GitHub.

Tahap 6 selesai untuk pekerjaan lokal dan pemeriksaan otomatis. Draft kontribusi
tersimpan di [SolidJS Adapter Contribution Draft](<SolidJS Adapter Contribution Draft.md>).
Tindakan eksternal yang tersisa adalah diskusi maintainer, menyiapkan fork/branch,
dan mengajukan PR. Workflow publish bersifat manual dan tidak memublikasikan paket
tanpa input versi serta secret npm.

## 5. File utama

| File | Fungsi |
| --- | --- |
| [UiGrid.tsx](projects/ui-grid-solid/src/UiGrid.tsx) | Lifecycle, options, API dan integrasi bridge |
| [cellRenderers.ts](projects/ui-grid-solid/src/cellRenderers.ts) | Renderer JSX, context, slot dan disposal |
| [headerRenderers.ts](projects/ui-grid-solid/src/headerRenderers.ts) | Renderer header JSX, sorting, context dan disposal |
| [detailRenderer.ts](projects/ui-grid-solid/src/detailRenderer.ts) | Renderer detail JSX, context expandable dan disposal |
| [cellEditors.ts](projects/ui-grid-solid/src/cellEditors.ts) | Renderer editor JSX, focus, commit/cancel dan disposal |
| [index.ts](projects/ui-grid-solid/src/index.ts) | Public exports |
| [UiGrid.test.tsx](projects/ui-grid-solid/src/UiGrid.test.tsx) | Tes integrasi adapter dan renderer |
| [ssr.test.mjs](projects/ui-grid-solid/scripts/ssr.test.mjs) | Tes server entry |
| [hydration.test.mjs](projects/ui-grid-solid/scripts/hydration.test.mjs) | Tes SSR → hydration → update → unmount pada build produksi |
| [package-consumer.test.mjs](projects/ui-grid-solid/scripts/package-consumer.test.mjs) | Tes instalasi tarball, tipe, JSX dan peer SolidJS |
| [SolidStart example](projects/ui-grid-solid/examples/solid-start/README.md) | Contoh route update data dan navigasi SolidStart v2 |
| [SolidStart tsconfig](projects/ui-grid-solid/examples/solid-start/tsconfig.json) | Mengunci JSX runtime ke `@solidjs/web` dan memeriksa route contoh |
| [main.tsx](projects/ui-grid-solid/demo/main.tsx) | Demo Solid |
| [README.md](projects/ui-grid-solid/README.md) | Panduan penggunaan package |
| [build-solid.mjs](scripts/build-solid.mjs) | Build core → vanilla → Solid lintas platform |
| [ci-solid.yml](.github/workflows/ci-solid.yml) | Build dan tes adapter Solid di pull request/push terkait |
| [publish-solid.yml](.github/workflows/publish-solid.yml) | Publish manual package setelah dependency internal tersedia |

## 6. Perintah kerja

Dari root repo pada PowerShell:

```powershell
# Pasang dependency package Solid sesuai lockfile
npm.cmd ci --prefix projects/ui-grid-solid

# Build dependency internal dan adapter
npm.cmd run build:solid

# Tes integrasi, SSR, hydration dan consumer tarball; jalankan build dahulu
npm.cmd run test:solid

# Jalankan demo
npm.cmd run start:solid
```

Dependency root repo juga harus sudah terpasang. Perintah di atas tidak
menggantikan full test suite atau production build seluruh repo.

## 7. Cara memperbarui dokumen ini

Setelah menyelesaikan satu tahap:

1. Centang pekerjaan yang implementasi dan validasinya benar-benar selesai.
2. Catat hasil tes terbaru beserta batas cakupannya.
3. Perbarui daftar pekerjaan tersisa dan tanggal dokumen.
4. Bedakan status lokal, review upstream, merge, dan publikasi package.

Pekerjaan lokal Tahap 6 sudah selesai. Prioritas berikutnya adalah review
maintainer dan pembuatan branch/PR setelah diminta. Dua validasi browser Tahap 1 tetap perlu dijalankan ketika browser runtime
tersedia: scroll berulang pada `http://127.0.0.1:5173/?stress` dan heap snapshot
sebelum serta sesudah siklus mount/unmount.
