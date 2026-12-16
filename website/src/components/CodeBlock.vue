<script setup>
import { computed, ref } from 'vue'

const props = defineProps({
  code: { type: String, required: true },
  lang: { type: String, default: 'rust' },
  label: { type: String, default: '' },
})

const copied = ref(false)

const KEYWORDS = new Set([
  'use', 'let', 'mut', 'fn', 'pub', 'struct', 'enum', 'impl', 'if', 'else',
  'for', 'in', 'while', 'loop', 'match', 'return', 'true', 'false', 'as',
  'cargo', 'git', 'run', 'test', 'assert', 'assert_eq', 'assert_ne', 'println',
])

const TOK_RE = /(\/\/[^\n]*|#[^\n]*|"(?:\\.|[^"\\])*"|\b\d+(?:[._]\d+)*\b|\b[A-Z][A-Za-z0-9_]*\b|\b[a-z_][a-zA-Z0-9_]*(?=\s*\()|\b[a-z_][a-zA-Z0-9_]*\b)/g

const tokens = computed(() => {
  const src = props.code
  const out = []
  let last = 0
  for (const match of src.matchAll(TOK_RE)) {
    const idx = match.index ?? 0
    if (idx > last) {
      out.push({ cls: '', text: src.slice(last, idx) })
    }
    const word = match[0]
    let cls = ''
    if (word.startsWith('//') || (props.lang !== 'rust' && word.startsWith('#'))) {
      cls = 'tok-cm'
    } else if (word.startsWith('"')) {
      cls = 'tok-str'
    } else if (/^\d/.test(word)) {
      cls = 'tok-num'
    } else if (/^[A-Z]/.test(word)) {
      cls = 'tok-type'
    } else if (KEYWORDS.has(word)) {
      cls = 'tok-kw'
    } else if (src[idx + word.length] === '(' || src[idx + word.length] === '!') {
      cls = 'tok-fn'
    }
    out.push({ cls, text: word })
    last = idx + word.length
  }
  if (last < src.length) {
    out.push({ cls: '', text: src.slice(last) })
  }
  return out
})

async function copyCode() {
  try {
    await navigator.clipboard.writeText(props.code)
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 1500)
  } catch {
    copied.value = false
  }
}
</script>

<template>
  <div class="code-wrap">
    <div class="code-head">
      <span class="mono">{{ label || lang }}</span>
      <button type="button" class="copy-btn" :class="{ copied }" @click="copyCode">
        {{ copied ? '✓ Tersalin' : 'Salin Kode' }}
      </button>
    </div>
    <pre class="code-pre"><code><span v-for="(t, i) in tokens" :key="i" :class="t.cls">{{ t.text }}</span></code></pre>
  </div>
</template>
