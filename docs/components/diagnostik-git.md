# Komponen Diagnostik & Git

Kelompok ini berisi 2 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## DiagnosticIndicator

![Preview DiagnosticIndicator](../previews/diagnostic-indicator.svg)

Ringkasan error/peringatan untuk bilah status.

```rust
let counts = DiagnosticCounts::from_severities([DiagnosticSeverity::Error, DiagnosticSeverity::Warning]);
let indicator = DiagnosticIndicator::new(counts);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## GitStatusIndicator

![Preview GitStatusIndicator](../previews/git-status-indicator.svg)

Status Git per berkas beserta label diff.

```rust
let status = GitStatusIndicator::new("src/main.rs", GitFileStatus::Modified);
assert_eq!(status.file_name(), "main.rs");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
