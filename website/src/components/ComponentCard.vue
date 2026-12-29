<script setup>
import { ref } from 'vue'
import CodeBlock from './CodeBlock.vue'

const props = defineProps({
  component: { type: Object, required: true },
})

const emit = defineEmits(['open'])
const showCode = ref(false)
const base = import.meta.env.BASE_URL
</script>

<template>
  <article class="comp-card">
    <div class="comp-card-head">
      <h3 class="comp-title">{{ component.name }}</h3>
      <span class="cat-pill">{{ component.category }}</span>
    </div>

    <p class="comp-summary">{{ component.summary }}</p>

    <button
      type="button"
      class="preview-frame"
      :title="`Buka dokumentasi ${component.name}`"
      :aria-label="`Buka dokumentasi ${component.name}`"
      @click="emit('open', component.slug)"
    >
      <img
        v-if="!component.noPreview"
        :src="`${base}previews/${component.slug}.png`"
        :alt="`Pratinjau ${component.name} iced`"
        loading="lazy"
      />
      <span v-else class="mono" style="font-size: 12px; color: var(--muted); padding: 24px 12px; text-align: center">
        Lihat live di <code style="color: var(--accent)">nyawit-showcase</code>
      </span>
    </button>

    <CodeBlock v-if="showCode" :code="component.code" lang="rust" :label="`${component.name}.rs`" />

    <div class="comp-card-foot">
      <button type="button" class="mini-btn" @click="showCode = !showCode">
        {{ showCode ? 'Tutup Kode' : '</> Contoh Kode' }}
      </button>
      <button type="button" class="mini-btn" @click="emit('open', component.slug)">
        Detail &amp; API →
      </button>
    </div>
  </article>
</template>
