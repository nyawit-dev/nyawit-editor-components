# Komponen Kolaborasi & Agen

Empat komponen khusus sesi kolaborasi multi-pengguna, asisten agen AI, dan tampilan pintasan keyboard lintas platform. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Facepile

Deretan bertumpuk avatar kolaborator yang otomatis meringkas sisa peserta ke dalam badge `+N` bila melebihi `max_visible`.

![Pratinjau Facepile](../previews/facepile.png)

```rust
use nyawit_components::collab::{Facepile, ParticipantAvatar};

let mut kolaborator = Facepile::new(vec![
    ParticipantAvatar::new("Sari Kusuma", 0),
    ParticipantAvatar::new("Budi Santoso", 1),
    ParticipantAvatar::new("Rina Wijaya", 2),
    ParticipantAvatar::new("Dewi Lestari", 3),
]);
kolaborator.max_visible = 3;
assert_eq!(kolaborator.visible_participants().len(), 3);
assert_eq!(kolaborator.overflow_label().as_deref(), Some("+1"));
```

**Kustomisasi & API:**
- `max_visible: usize` — batas avatar penuh sebelum diringkas menjadi badge `+N`.
- `visible_participants()`, `overflow_label()`, `online_count()`, `add(...)`, `remove_by_name(...)`, `summary()`.

---

## ParticipantAvatar

Avatar kolaborator lengkap dengan cincin indikator suara aktif (`speaking`), status kehadiran (`PresenceStatus`), dan warna identitas unik.

![Pratinjau ParticipantAvatar](../previews/participant-avatar.png)

```rust
use nyawit_components::collab::{ParticipantAvatar, PresenceStatus};

let mut peserta = ParticipantAvatar::new("Budi Santoso", 1);
peserta.status = PresenceStatus::Online;
peserta.speaking = true;
assert!(peserta.ring_visible());
assert!(!peserta.accessibility_label().is_empty());
```

**Kustomisasi & API:**
- `status: PresenceStatus` — `Online`, `Away`, `Busy`, atau offline.
- `speaking: bool` & `is_self: bool` — memicu cincin sorotan aktif (`ring_visible()`).
- `color: ParticipantColor` — dihitung otomatis dari indeks agar warna tiap peserta konsisten dengan kursor kolaboratifnya.

---

## AgentPanel

Panel asisten AI multi-utas (`AgentThread`) yang mengelola daftar percakapan, riwayat pesan, lampiran, dan kotak masukan prompt (`PromptInput`).

![Pratinjau AgentPanel](../previews/agent-panel.png)

```rust
use nyawit_components::collab::{AgentPanel, AgentThread};

let mut panel = AgentPanel::new();
let thread = AgentThread::new("t1", "Refactor Highlighter");
panel.add_thread(thread);
panel.prompt.insert("Tambahkan contoh lengkap di docs");

let terkirim = panel.submit_prompt();
assert_eq!(terkirim.as_deref(), Some("Tambahkan contoh lengkap di docs"));
assert!(panel.active_thread().is_some());
```

**Kustomisasi & API:**
- `add_thread(AgentThread::new(id, title))` & `active_thread()`.
- `prompt: PromptInput` — mendukung `insert(...)`, validasi kirim, dan penanda `submitting`.
- `submit_prompt() -> Option<String>` & `is_busy()`.

---

## KeybindingDisplay

Parser dan pemformat tampilan pintasan keyboard (seperti `Ctrl+S`, `Ctrl+K Ctrl+C`, atau `⌘S` di macOS) dengan label aksesibilitas.

![Pratinjau KeybindingDisplay](../previews/keybinding-display.png)

```rust
use nyawit_components::collab::{KeybindingDisplay, Platform};

let simpan = KeybindingDisplay::parse("Ctrl+S", Platform::Linux).unwrap();
let komentar = KeybindingDisplay::parse("Ctrl+/", Platform::Windows).unwrap();
assert_eq!(simpan.format(), "Ctrl+S");
assert_eq!(komentar.format(), "Ctrl+/");
```

**Kustomisasi & API:**
- `KeybindingDisplay::parse(spec, platform)` & `KeybindingDisplay::single(...)`.
- `Platform` — memformat tombol modifier sesuai sistem operasi target.
- `format()`, `accessibility_label()`, `is_chord_sequence()`.
