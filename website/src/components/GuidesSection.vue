<script setup>
import { ref } from 'vue'
import CodeBlock from './CodeBlock.vue'
import {
  CARGO_INSTALL_TOML,
  CUSTOM_STYLE_CODE,
  DENSITY_CODE,
  EDITOR_SHORTCUTS,
  FIRST_EXAMPLE_CODE,
  KEYMAP_CUSTOM_CODE,
  RELEASE_TAG,
  RELEASE_URL,
  REPO_URL,
  SAMPLE_COMMANDS,
  SCALE_VISUAL_CODE,
  THEME_CUSTOM_CODE,
  THEME_TOKENS,
  WORKSPACE_CRATES,
} from '../data/guides'

defineProps({
  section: { type: String, required: true },
})

const emit = defineEmits(['navigate'])
const base = import.meta.env.BASE_URL
const copiedHex = ref('')

async function copyHex(hex) {
  try {
    await navigator.clipboard.writeText(hex)
    copiedHex.value = hex
    setTimeout(() => {
      copiedHex.value = ''
    }, 1200)
  } catch {
    copiedHex.value = ''
  }
}
</script>

<template>
  <!-- MEMULAI -->
  <div v-if="section === 'memulai'">
    <section class="doc-section">
      <h2>Memulai dengan nyawit-editor-components</h2>
      <p style="color: var(--muted)">
        Prasyarat: <strong>Rust 1.90+</strong> (Edition 2021). Seluruh crate inti bersifat
        framework-agnostic tanpa dependensi sistem grafis, sedangkan showcase GPUI memakai
        <code>gpui 0.3</code>.
      </p>

      <h3>Instalasi via Cargo.toml</h3>
      <CodeBlock :code="CARGO_INSTALL_TOML" lang="toml" label="Cargo.toml" />
      <p class="muted">
        Versi <code>0.1</code> tersedia resmi di crates.io. Fitur terbaru (18 komponen Material
        Design 3, kustomisasi per-komponen, scale &amp; density) saat ini ada di branch
        <code>main</code> GitHub dan bisa dipakai lewat git dependency sampai rilis crates.io
        berikutnya.
      </p>

      <h3>Contoh Pertama</h3>
      <CodeBlock :code="FIRST_EXAMPLE_CODE" lang="rust" label="src/main.rs" />
    </section>

    <section class="doc-section">
      <h2>Menjalankan Sampel Proyek &amp; Contoh Kode</h2>
      <p style="color: var(--muted)">
        Di dalam aplikasi <strong>nyawit-showcase</strong>, klik tombol <code>&lt;/&gt;</code> di
        kartu komponen mana saja untuk melihat contoh kode Rust-nya langsung di panel CodeEditor.
      </p>
      <CodeBlock :code="SAMPLE_COMMANDS" lang="sh" label="Terminal" />
    </section>
  </div>

  <!-- ARSITEKTUR -->
  <div v-else-if="section === 'arsitektur'">
    <section class="doc-section">
      <h2>Arsitektur Clean-Room</h2>
      <p style="color: var(--muted)">
        Seluruh komponen dibangun clean-room oleh Nyawit Dev dengan lisensi
        <strong>GPL-3.0-or-later</strong> tanpa menyalin kode pihak lain.
      </p>

      <div class="table-wrap"><table class="doc-table">
        <thead>
          <tr>
            <th>Crate</th>
            <th>Tanggung Jawab</th>
            <th>Dependensi</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="c in WORKSPACE_CRATES" :key="c.name">
            <td><code class="mono" style="color: var(--accent)">{{ c.name }}</code></td>
            <td>{{ c.role }}</td>
            <td style="color: var(--muted)">{{ c.deps }}</td>
          </tr>
        </tbody>
      </table></div>

      <h3>Aliran Data Editor</h3>
      <CodeBlock
        :code="`Input Native (Mouse / Keyboard)\n   │\n   ▼  (Adapter GPUI / Terminal)\nKeyEvent ──Keymap──▶ Action / Selection\n                        │\n                        ▼\n               EditorState.apply(action) ──▶ EditorEffect { text_changed, selection_changed }\n                        │\n                        ▼\nAdapter Render: baris terlihat + HighlightSpan + selection + Theme + Gutter + Minimap`"
        lang="text"
        label="Aliran Data"
      />
    </section>
  </div>

  <!-- KUSTOMISASI -->
  <div v-else-if="section === 'kustomisasi'">
    <section class="doc-section">
      <h2>Tema Hutan Malam &amp; Hutan Siang</h2>
      <p style="color: var(--muted)">
        Klik salah satu kotak warna di bawah untuk menyalin kode heksadesimal token tema
        {{ copiedHex ? `(tersalin: ${copiedHex})` : '' }}.
      </p>

      <div class="swatch-grid">
        <button
          v-for="tok in THEME_TOKENS"
          :key="tok.name"
          type="button"
          class="swatch-card"
          :title="`Salin ${tok.dark}`"
          @click="copyHex(tok.dark)"
        >
          <div
            class="swatch-color"
            :style="{ background: `linear-gradient(135deg, ${tok.dark} 50%, ${tok.light} 50%)` }"
          />
          <span class="swatch-text">
            <span class="mono" style="display: block; font-size: 12.5px; font-weight: 600">{{ tok.name }}</span>
            <span class="mono" style="display: block; font-size: 11.5px; color: var(--muted)">
              {{ tok.dark }} · {{ tok.light }}
            </span>
          </span>
        </button>
      </div>

      <h3>Membuat Tema Turunan</h3>
      <CodeBlock :code="THEME_CUSTOM_CODE" lang="rust" label="Tema Kustom" />

      <h3>Keymap &amp; Action Editor</h3>
      <CodeBlock :code="KEYMAP_CUSTOM_CODE" lang="rust" label="Keymap" />
    </section>

    <section class="doc-section">
      <h2>Kustomisasi Per-Komponen Dinamis (ala Material 3)</h2>
      <p class="muted">
        Setiap komponen dari 67 katalog bisa disesuaikan per-instance tanpa mengubah tema global,
        seperti parameter <code>colors</code>/<code>shape</code>/<code>contentPadding</code>/<code>elevation</code>
        pada komponen Material 3 di Compose. Bungkus komponen dengan <code>.styled()</code>, lalu
        rantai builder-nya. Tanpa override, hasil <code>resolve</code> persis perilaku bawaan
        komponen + tema.
      </p>
      <CodeBlock :code="CUSTOM_STYLE_CODE" lang="rust" label="Override per-komponen" />
      <ul>
        <li><strong>Warna per keadaan</strong> — <code>background</code>/<code>foreground</code>/<code>border</code>/<code>no_border</code> untuk enabled, plus <code>disabled_*</code>, <code>hover_*</code>, <code>pressed_*</code>, <code>selected_*</code>; bentuk struct <code>StateColors</code> + <code>ComponentColors</code> juga tersedia lewat <code>.colors(...)</code>.</li>
        <li><strong>Bentuk</strong> — <code>.shape(radius)</code> keempat sudut, atau <code>.corners(CornerRadius::only(tl, tr, br, bl))</code> per sudut.</li>
        <li><strong>Padding konten</strong> — <code>.padding(nilai)</code>, <code>.content_padding(Padding::symmetric(horizontal, vertikal))</code>, atau <code>Padding::only(kiri, atas, kanan, bawah)</code>.</li>
        <li><strong>Ukuran</strong> — <code>.width(...)</code>, <code>.height(...)</code>, <code>.size(lebar, tinggi)</code>, <code>.font_size(...)</code>.</li>
        <li><strong>Elevasi &amp; alpha</strong> — <code>.elevation(dp)</code> (0 = tanpa bayangan), <code>.alpha(0.0..=1.0)</code>.</li>
      </ul>
      <div class="callout">
        Contoh di atas terverifikasi compiler di <code>docs_examples</code>
        (<code>contoh_kustomisasi_per_komponen</code>). Field komponen asli tetap bisa diakses
        lewat <code>Deref</code>, dan <code>.into_inner()</code> melepas bungkusnya.
      </div>
    </section>

    <section class="doc-section">
      <h2>Scale Visual (seperti <code>Modifier.scale</code> Compose)</h2>
      <p class="muted">
        Scale visual hanya mengubah gambar akhir dari titik pivot; ukuran layout dan komponen
        tetangga tidak berubah. <code>.scale(faktor)</code> seragam dari tengah,
        <code>.scale_xy(x, y)</code> terpisah per sumbu, <code>.scale_with_origin(faktor, pivot)</code>
        dari pivot bebas (<code>TransformOrigin::CENTER</code>, <code>TOP_START</code>, …,
        <code>BOTTOM_END</code>, atau fraksi 0.0–1.0).
      </p>
      <CodeBlock :code="SCALE_VISUAL_CODE" lang="rust" label="Scale visual &amp; pivot" />
    </section>

    <section class="doc-section">
      <h2>Density &amp; Font Scale (seperti <code>LocalDensity</code> Compose)</h2>
      <p class="muted">
        Density mengubah dp/sp menjadi piksel logis sehingga ukuran layout, padding, radius, dan
        font benar-benar berubah — beda dari scale visual di atas. Diatur global lewat tema
        (<code>with_density</code>/<code>with_density_factor</code>/<code>with_font_scale</code>),
        atau dioverride per komponen. Di showcase GPUI, seksi
        <strong>Kustomisasi &amp; Scale</strong> mendemokan semuanya secara interaktif.
      </p>
      <CodeBlock :code="DENSITY_CODE" lang="rust" label="Density &amp; font scale" />
    </section>
  </div>

  <!-- EDITOR KODE -->
  <div v-else-if="section === 'editor'">
    <section class="doc-section">
      <h2>Arsitektur CodeEditor &amp; Pintasan GPUI</h2>
      <p style="color: var(--muted)">
        <code>CodeEditor</code> menggabungkan <code>EditorState</code> (Rope, Selection, Undo/Redo),
        pewarnaan sintaks, <code>Gutter</code>, <code>Minimap</code>, <code>InlineDiagnostics</code>,
        <code>CompletionPopup</code>, <code>HoverPopup</code>, dan <code>FindReplaceBar</code>.
      </p>

      <div class="preview-frame large" style="margin: 16px 0 22px; cursor: default">
        <img :src="`${base}previews/code-editor.png`" alt="Pratinjau CodeEditor GPUI" />
      </div>

      <h3>Kontrol &amp; Pintasan Interaktif</h3>
      <div class="table-wrap"><table class="doc-table">
        <thead>
          <tr>
            <th>Pintasan / Aksi</th>
            <th>Perilaku di Showcase GPUI</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="sc in EDITOR_SHORTCUTS" :key="sc.keys">
            <td><code class="mono" style="color: var(--accent)">{{ sc.keys }}</code></td>
            <td>{{ sc.action }}</td>
          </tr>
        </tbody>
      </table></div>

      <div style="margin-top: 16px">
        <button type="button" class="btn-primary" @click="emit('navigate', 'komponen/code-editor')">
          Buka Dokumentasi Lengkap CodeEditor →
        </button>
      </div>
    </section>
  </div>

  <!-- RILIS & PROVENANCE -->
  <div v-else-if="section === 'rilis'">
    <section class="doc-section">
      <h2>Rilis Library ({{ RELEASE_TAG }}) &amp; Sampel Proyek</h2>
      <p style="color: var(--muted)">
        Paket library inti (<code>nyawit-components</code>, <code>nyawit-editor</code>,
        <code>nyawit-editor-core</code>, <code>nyawit-editor-theme</code>,
        <code>nyawit-editor-highlight</code>, <code>nyawit-editor-gpui</code>) beserta arsip
        <code>.crate</code> dan binary sampel dirilis melalui GitHub Releases.
      </p>

      <div class="hero-actions" style="margin: 16px 0 22px">
        <a :href="`${RELEASE_URL}/tag/${RELEASE_TAG}`" target="_blank" rel="noreferrer" class="btn-primary">
          Unduh Rilis {{ RELEASE_TAG }} di GitHub ↗
        </a>
        <a :href="REPO_URL" target="_blank" rel="noreferrer" class="btn-secondary">
          Lihat Kode Sumber di GitHub ↗
        </a>
      </div>

      <h3>Menggunakan via Git Dependency</h3>
      <CodeBlock
        :code="`nyawit-components = { git = &quot;${REPO_URL}&quot;, tag = &quot;${RELEASE_TAG}&quot; }\nnyawit-editor = { git = &quot;${REPO_URL}&quot;, tag = &quot;${RELEASE_TAG}&quot; }`"
        lang="toml"
        label="Cargo.toml (tag rilis)"
      />

      <h3>Lisensi &amp; Provenance</h3>
      <p style="color: var(--muted); margin-bottom: 0">
        Berlisensi <strong>GPL-3.0-or-later</strong> atas pilihan pemilik Nyawit Dev. Seluruh
        komponen, editor core, highlighter, tema Hutan, dan renderer GPUI dibangun clean-room.
      </p>
    </section>
  </div>
</template>
