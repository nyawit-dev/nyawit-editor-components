# Provenance

## Lisensi repo

Repo ini berlisensi **GPL-3.0-or-later** (lihat `LICENSE`, teks GNU GPL v3).
Keputusan pemilik: 2026-12-16, agar komponen Zed dapat disalin secara sah.

## Komponen yang disalin dari Zed

| Asal | Tujuan | Lisensi |
| --- | --- | --- |
| `zed-industries/zed` `crates/ui` @ `617112c` | `vendor/zed-ui/` | GPL-3.0-or-later |

- Disalin apa adanya (111 file Rust, ~1,4 MB) termasuk `LICENSE-GPL` bawaan
  crate tersebut di `vendor/zed-ui/LICENSE-GPL`.
- File sumber Zed tidak membawa header copyright per-file; atribusi lisensi
  crate dinyatakan di `vendor/zed-ui/Cargo.toml` (`license = "GPL-3.0-or-later"`)
  dan file `LICENSE-GPL` tersebut, keduanya dipertahankan utuh.
- Copyright komponen tersebut milik Zed Industries, Inc. dan kontributornya.
- Isi komponen: button, icon, label, avatar, chip, tab/tab_bar, list,
  data_table, context_menu, dropdown_menu, popover, modal, tooltip, toggle,
  scrollbar, tree_view_item, notification, banner, callout, divider, dan
  lainnya (daftar lengkap di `vendor/zed-ui/src/components/`).

### Status integrasi (jujur)

`vendor/zed-ui` **belum terhubung ke build workspace** dan dikecualikan lewat
`exclude` di `Cargo.toml` root. Crate `ui` Zed bergantung pada crate monorepo
Zed lain (`gpui`, `theme`, `icons`, `component`, `menu`, `ui_macros`, dll.)
yang belum disediakan di repo ini, jadi komponennya belum bisa di-compile di
sini. Ia disertakan sebagai sumber resmi untuk diintegrasikan bertahap:
menyediakan dependensi GPUI + theme, lalu mengadaptasi komponen satu per satu
ke crate Nyawit. Yang terverifikasi compile + tes adalah crate editor orisinal
di `crates/`.

## Kode orisinal Nyawit Dev

Crate di `crates/` dan demo di `examples/demo/` adalah implementasi orisinal
Nyawit Dev (fase-1, sebelumnya MIT, kini dirilis di bawah GPL-3.0-or-later
bersama repo ini).

## Dependensi eksternal

`tree-sitter`, `tree-sitter-rust`, `tree-sitter-json` — MIT.
GPUI (bila dihubungkan) — Apache-2.0.
