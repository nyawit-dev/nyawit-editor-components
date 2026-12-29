<script setup>
import { computed } from 'vue'
import { COMPONENTS } from '../data/components'
import CodeBlock from './CodeBlock.vue'

const props = defineProps({
  component: { type: Object, required: true },
})

const emit = defineEmits(['open', 'filter-category'])
const base = import.meta.env.BASE_URL

const idx = computed(() => COMPONENTS.findIndex((c) => c.slug === props.component.slug))
const prevComp = computed(() => (idx.value > 0 ? COMPONENTS[idx.value - 1] : null))
const nextComp = computed(() =>
  idx.value >= 0 && idx.value < COMPONENTS.length - 1 ? COMPONENTS[idx.value + 1] : null,
)
const siblings = computed(() =>
  COMPONENTS.filter(
    (c) => c.categorySlug === props.component.categorySlug && c.slug !== props.component.slug,
  ),
)
</script>

<template>
  <div>
    <div class="breadcrumb">
      <button type="button" class="mini-btn" @click="emit('filter-category', 'all')">
        ← Katalog 76 Komponen
      </button>
      <span>/</span>
      <button
        type="button"
        class="mini-btn"
        @click="emit('filter-category', component.categorySlug)"
      >
        {{ component.category }}
      </button>
      <span>/</span>
      <strong style="color: var(--fg)">{{ component.name }}</strong>
    </div>

    <section class="doc-section">
      <div class="comp-card-head" style="margin-bottom: 8px">
        <h1 class="page-title" style="margin: 0">{{ component.name }}</h1>
        <span class="cat-pill">{{ component.category }}</span>
      </div>
      <p style="margin: 0 0 18px; color: var(--muted)">{{ component.summary }}</p>

      <h3>Pratinjau iced Asli</h3>
      <div class="preview-frame large" style="margin-bottom: 20px">
        <img
          v-if="!component.noPreview"
          :src="`${base}previews/${component.slug}.png`"
          :alt="`Pratinjau ${component.name}`"
        />
        <span v-else class="mono" style="font-size: 13px; color: var(--muted); padding: 36px 16px; text-align: center">
          Belum ada gambar statis untuk {{ component.name }} — jalankan
          <code style="color: var(--accent)">cargo run -p nyawit-showcase</code>
          untuk melihat tampilan iced live.
        </span>
      </div>

      <h3>Contoh Kode Rust (Terverifikasi Compiler)</h3>
      <CodeBlock
        :code="component.code"
        lang="rust"
        :label="`examples/demo/src/bin/docs_examples.rs · ${component.name}`"
      />

      <h3>Kustomisasi &amp; API</h3>
      <ul class="api-list">
        <li v-for="(item, i) in component.api" :key="i">
          <code class="mono" style="color: var(--accent)">{{ item.symbol }}</code>
          <span style="color: var(--muted)"> — {{ item.desc }}</span>
        </li>
      </ul>

      <div style="margin-top: 18px; font-size: 13px; color: var(--muted)">
        Lihat juga contoh langsung di aplikasi sampel:
        <code class="mono">cargo run -p nyawit-showcase -- --contoh {{ component.name }}</code>
      </div>
    </section>

    <section v-if="siblings.length" class="doc-section">
      <h3 style="margin-top: 0">Komponen Lain di {{ component.category }}</h3>
      <div class="filter-bar" style="margin-bottom: 0">
        <button
          v-for="sib in siblings"
          :key="sib.slug"
          type="button"
          class="filter-chip"
          @click="emit('open', sib.slug)"
        >
          {{ sib.name }}
        </button>
      </div>
    </section>

    <div class="detail-nav">
      <button v-if="prevComp" type="button" class="btn-secondary" @click="emit('open', prevComp.slug)">
        ← {{ prevComp.name }}
      </button>
      <span v-else />
      <button v-if="nextComp" type="button" class="btn-secondary" @click="emit('open', nextComp.slug)">
        {{ nextComp.name }} →
      </button>
    </div>
  </div>
</template>
