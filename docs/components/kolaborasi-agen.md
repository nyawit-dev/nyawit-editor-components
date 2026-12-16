# Komponen Kolaborasi & agen

Kelompok ini berisi 4 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Facepile

![Preview Facepile](../previews/facepile.svg)

Tumpukan avatar peserta dengan label overflow +N.

```rust
let pile = Facepile::new(vec![ParticipantAvatar::new("Ringga Mungo", 0), ParticipantAvatar::new("Ayu B", 1)]);
assert_eq!(pile.total(), 2);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## ParticipantAvatar

![Preview ParticipantAvatar](../previews/participant-avatar.svg)

Avatar peserta: presence, warna palet, indikator bicara.

```rust
let person = ParticipantAvatar::new("Ringga Mungo", 0);
assert_eq!(person.initials(), "RM");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## AgentPanel

![Preview AgentPanel](../previews/agent-panel.svg)

Panel agen AI: utas, pesan streaming, tool-call, prompt.

```rust
let mut panel = AgentPanel::new();
panel.add_thread(AgentThread::new("1", "Utas baru"));
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## KeybindingDisplay

![Preview KeybindingDisplay](../previews/keybinding-display.svg)

Tampilan pintasan per platform macOS/Windows/Linux.

```rust
let keys = KeybindingDisplay::parse("ctrl+k", Platform::Windows).unwrap();
assert_eq!(keys.format(), "Ctrl+K");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
