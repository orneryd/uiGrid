# Implementasi Adapter SolidJS untuk uiGrid

Terakhir diperbarui: 11 September 2026.

Dokumen ini menjelaskan pekerjaan yang dilakukan untuk menambahkan
`@ornery/ui-grid-solid` ke repository uiGrid. Adapter memakai engine core dan
Web Component vanilla yang sudah ada. Seluruh integrasi framework berada di
`projects/ui-grid-solid`; source adapter Angular, React, vanilla, dan core tidak
diubah untuk kebutuhan khusus SolidJS.

## Tujuan implementasi

Adapter menyediakan komponen `UiGrid` yang dapat dipakai dalam aplikasi
SolidJS dengan kontrak `GridOptions` dan `UiGridApi` yang sama seperti target
framework lain. Sorting, filtering, grouping, pinning, selection, editing,
expandable row, pagination, dan virtualisasi tetap dijalankan oleh uiGrid.

```text
Aplikasi SolidJS
        ↓
UiGrid dan bridge renderer SolidJS
        ↓
<ui-grid-element>
        ↓
@ornery/ui-grid-core
```

## Package dan build

Package baru dibuat di `projects/ui-grid-solid` dengan beberapa entry:

- `dist/index.js` untuk browser;
- `dist/server.js` untuk server-side rendering;
- deklarasi TypeScript di `dist/*.d.ts`;
- source condition `solid` agar compiler SolidStart dapat memproses JSX sesuai
  targetnya.

Build package memakai Vite untuk entry browser dan server, kemudian TypeScript
untuk deklarasi tipe. Script root `build:solid`, `test:solid`, dan `start:solid`
ditambahkan agar adapter dapat dibangun, diuji, dan dijalankan dari root repo.
Sinkronisasi versi monorepo juga mencakup package SolidJS.

## Komponen dan lifecycle

`UiGrid` merender host SolidJS, memuat module vanilla hanya pada client, lalu
membuat `<ui-grid-element>` di dalam host tersebut. Pendekatan ini mencegah
akses `HTMLElement` atau DOM ketika server melakukan render.

Options yang berubah diterapkan pada elemen yang sama sehingga state interaktif
seperti sorting dan urutan kolom tetap bertahan. Callback `onRegisterApi` pada
props maupun options menerima API kompatibel. Operasi API yang mengubah grid
juga menyegarkan context renderer SolidJS setelah engine selesai bekerja.

Saat komponen dilepas, adapter:

- membatalkan mount client yang belum selesai;
- melepas root renderer dan editor SolidJS;
- menghapus subscription bridge;
- membersihkan listener benchmark;
- menghapus elemen vanilla dari host.

Versi development yang dipakai adalah `solid-js@2.0.0-rc.4` dan
`@solidjs/web@2.0.0-rc.4`. Pada versi tersebut, package `solid-js` yang diuji
tidak mengekspor `onMount`. Karena itu, mount client memakai `createEffect`
dua argumen dengan guard `isServer`, sedangkan pembaruan options memakai effect
reaktif terpisah.

## Renderer JSX

### Cell renderer

Prop `cellRenderers` memetakan nama kolom ke fungsi renderer JSX. Bridge memakai
`setFrameworkRenderedSlots()` dan event `cellSlotsChanged` untuk memasang JSX ke
light DOM slot milik Web Component.

Context menyediakan getter reaktif `value`, `$implicit`, `row`, `column`, dan
`rowIndex`. Root dipertahankan selama identitas slot sama sehingga signal lokal
tidak hilang ketika nilai berubah. Root dilepas ketika cell difilter, dihapus,
keluar dari area virtualisasi, atau grid di-unmount.

### Header renderer

Prop `headerRenderers` menyediakan JSX header dengan context reaktif untuk
nilai dan definisi kolom. Bridge mengikuti perubahan judul, visibility, dan
urutan kolom serta membersihkan root yang tidak lagi dipakai.

Header kustom menggantikan isi header bawaan. Jika aplikasi membutuhkan kontrol
sort, grouping, atau pinning bawaan, kolom tersebut sebaiknya memakai header
default. Demo utama memakai header default agar seluruh tombol aksi terlihat.

### Detail renderer

Prop `detailRenderer` merender isi expandable row. Context `row`, `$implicit`,
`rowIndex`, dan `expanded` bersifat reaktif. Lifecycle mengikuti expand,
collapse, perubahan data, sorting, tinggi detail, dan virtualisasi.

### Cell editor

Prop `cellEditors` memetakan nama kolom ke editor JSX. Implementasi berada
sepenuhnya di package SolidJS dan mengikuti event editing publik serta Grid API.
Context menyediakan `value`, `row`, `column`, `rowIndex`, `setValue`, `commit`,
dan `cancel`.

Kontrol pertama menerima focus saat editing dimulai. Enter melakukan commit,
Escape melakukan cancel, dan perpindahan focus ke luar editor melakukan commit.
Parsing, validasi, pembaruan nested field, dan event edit tetap ditangani engine
uiGrid.

## Error handling dan benchmark

Error pada renderer atau editor diisolasi agar grid tetap hidup. Error dikirim
ke prop `onError`; renderer yang gagal dapat dipasang kembali pada pembaruan
options berikutnya. Jika callback tidak tersedia, error diteruskan ke mekanisme
global browser.

API benchmark dibungkus agar hasil `benchmark()` dan event `benchmarkComplete`
baru selesai setelah pekerjaan bridge SolidJS turut selesai. Dengan demikian,
angka benchmark mencakup renderer framework dan bukan hanya engine vanilla.

## SSR, hydration, dan SolidStart

Server entry hanya menghasilkan host yang aman tanpa browser globals. Tes
hydration mengambil HTML dari build server, menghidrasinya dengan build browser,
memperbarui data, lalu melepas grid seperti saat navigasi route.

Contoh di `projects/ui-grid-solid/examples/solid-start` memakai
`jsxImportSource: "@solidjs/web"`. Konfigurasi ini mencegah TypeScript memilih
tipe JSX React dan memastikan `UiGrid` dikenali sebagai komponen SolidJS.

## Demo

Demo utama memuat 100.000 row dan delapan kolom untuk menguji virtualisasi,
horizontal scrolling, sorting, grouping, filtering, column moving, expandable
row, serta cell editing. Styling halaman dan projected renderer berada di
`projects/ui-grid-solid/demo/styles.css`. Warna internal grid diatur melalui
CSS custom properties publik `--ui-grid-*` tanpa menembus Shadow DOM.

Route `?stress` mencatat jumlah renderer aktif, puncak renderer, dan renderer
yang sudah dilepas melalui atribut dataset. Harness tersebut disiapkan untuk
scroll test dan heap profiling pada browser nyata.

## Pengujian yang dilakukan

| Pemeriksaan | Hasil |
| --- | --- |
| Integrasi SolidJS | 27 tes lulus |
| SSR | 1 tes lulus |
| Hydration | 1 tes lulus |
| Consumer tarball | Instalasi, TypeScript strict, JSX build, dan peer resolution lulus |
| Core TypeScript | 41 file dan 273 tes lulus |
| Vanilla | 150 tes lulus |
| React | 19 tes lulus |
| Angular | 4 file dan 48 tes lulus |
| Rust | 69 tes dan seluruh doc-test lulus |
| Rust checks | Format, Clippy `-D warnings`, dan target WASM lulus |
| WASM | Build release target bundler dan web lulus |
| Production build | Core, vanilla, React, SolidJS, WASM, dan Angular lulus |

Tes SolidJS mencakup sinkronisasi options, persistensi sorting, custom row
identity, nested field, API refresh, column moving, beberapa grid, unmount
berulang, error recovery, renderer cell/header/detail/editor, keyboard,
validation, benchmark, dan virtualisasi 100.000 row.

## CI dan publikasi

Workflow `.github/workflows/ci-solid.yml` membangun dependency internal dan
menjalankan seluruh pemeriksaan package SolidJS pada pull request terkait.
Workflow `.github/workflows/publish-solid.yml` bersifat manual, memeriksa bahwa
versi core dan vanilla sudah tersedia di npm, menyelaraskan versi peer, menguji
package, lalu memublikasikannya menggunakan secret npm.

Publikasi belum dilakukan. Diskusi maintainer, branch kontribusi, dan pull
request juga tetap merupakan pekerjaan eksternal yang terpisah dari status
implementasi lokal.

## File utama

| File | Tanggung jawab |
| --- | --- |
| `src/UiGrid.tsx` | Lifecycle, sinkronisasi options, API, SSR guard, dan cleanup |
| `src/cellRenderers.ts` | Bridge JSX cell dan disposal virtualisasi |
| `src/headerRenderers.ts` | Bridge JSX header dan perubahan kolom |
| `src/detailRenderer.ts` | Bridge expandable detail |
| `src/cellEditors.ts` | Editor JSX, focus, commit, cancel, dan cleanup |
| `src/UiGrid.test.tsx` | Tes integrasi adapter |
| `scripts/ssr.test.mjs` | Tes server entry |
| `scripts/hydration.test.mjs` | Tes server render sampai unmount |
| `scripts/package-consumer.test.mjs` | Tes tarball pada consumer terpisah |
| `demo/main.tsx` | Demo fitur dengan 100.000 row |
| `examples/solid-start` | Contoh integrasi SolidStart |
