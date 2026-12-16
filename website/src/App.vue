<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import CodeBlock from './components/CodeBlock.vue'
import ComponentCard from './components/ComponentCard.vue'
import ComponentDetail from './components/ComponentDetail.vue'
import GuidesSection from './components/GuidesSection.vue'
import { CATEGORIES, COMPONENTS } from './data/components'
import { CARGO_INSTALL_TOML, RELEASE_TAG, RELEASE_URL, REPO_URL } from './data/guides'

const base = import.meta.env.BASE_URL
const theme = ref(localStorage.getItem('nyawit-theme') || 'dark')
const route = ref(parseHash(window.location.hash))
const categoryFilter = ref('all')
const query = ref('')
const sidebarOpen = ref(false)
const searchInput = ref(null)

function parseHash(raw) {
  const clean = (raw || '').replace(/^#\/?/, '').trim()
  if (!clean) return 'beranda'
  return clean
}

function navigate(next) {
  window.location.hash = `#/${next}`
  route.value = next
  sidebarOpen.value = false
  window.scrollTo({ top: 0, behavior: 'smooth' })
}

function openCategory(slug) {
  categoryFilter.value = slug
  if (route.value !== 'katalog') {
    navigate('katalog')
  }
}

function toggleTheme() {
  theme.value = theme.value === 'dark' ? 'light' : 'dark'
  document.documentElement.setAttribute('data-theme', theme.value)
  localStorage.setItem('nyawit-theme', theme.value)
}

function onHashChange() {
  route.value = parseHash(window.location.hash)
}

function onKeyDown(e) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    searchInput.value?.focus()
  }
}

onMounted(() => {
  document.documentElement.setAttribute('data-theme', theme.value)
  window.addEventListener('hashchange', onHashChange)
  window.addEventListener('keydown', onKeyDown)
})

onBeforeUnmount(() => {
  window.removeEventListener('hashchange', onHashChange)
  window.removeEventListener('keydown', onKeyDown)
})

const selectedComponent = computed(() => {
  if (!route.value.startsWith('komponen/')) return null
  const slug = route.value.slice('komponen/'.length)
  return COMPONENTS.find((c) => c.slug === slug) || null
})

const filteredComponents = computed(() => {
  const q = query.value.trim().toLowerCase()
  return COMPONENTS.filter((c) => {
    if (categoryFilter.value !== 'all' && c.categorySlug !== categoryFilter.value) {
      return false
    }
    if (!q) return true
    return (
      c.name.toLowerCase().includes(q) ||
      c.summary.toLowerCase().includes(q) ||
      c.category.toLowerCase().includes(q) ||
      c.code.toLowerCase().includes(q)
    )
  })
})

function onSearchInput() {
  if (query.value.trim() && route.value !== 'katalog') {
    route.value = 'katalog'
    window.location.hash = '#/katalog'
  }
}
</script>

<template>
  <div>
    <!-- TOP NAVBAR -->
    <header class="topbar">
      <div style="display: flex; align-items: center; gap: 10px">
        <button type="button" class="mobile-menu-btn" @click="sidebarOpen = !sidebarOpen">
          ☰
        </button>
        <button type="button" class="brand" @click="navigate('beranda')">
          <span>🌿 Nyawit Editor</span>
          <span class="brand-badge">{{ RELEASE_TAG }}</span>
        </button>
      </div>

      <nav class="nav-links" aria-label="Navigasi utama">
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'beranda' }"
          @click="navigate('beranda')"
        >
          Beranda
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'katalog' || selectedComponent }"
          @click="openCategory('all')"
        >
          49 Komponen
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'memulai' }"
          @click="navigate('memulai')"
        >
          Memulai
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'arsitektur' }"
          @click="navigate('arsitektur')"
        >
          Arsitektur
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'kustomisasi' }"
          @click="navigate('kustomisasi')"
        >
          Tema
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'editor' }"
          @click="navigate('editor')"
        >
          CodeEditor
        </button>
        <button
          type="button"
          class="nav-btn"
          :class="{ active: route === 'rilis' }"
          @click="navigate('rilis')"
        >
          Rilis
        </button>
      </nav>

      <div class="topbar-right">
        <div class="search-box">
          <span class="search-icon">⌕</span>
          <input
            ref="searchInput"
            v-model="query"
            type="search"
            class="search-input"
            placeholder="Cari komponen atau API..."
            @input="onSearchInput"
          />
          <span class="search-kbd mono">Ctrl K</span>
        </div>

        <button type="button" class="icon-pill" @click="toggleTheme">
          {{ theme === 'dark' ? '☀ Siang' : '🌙 Malam' }}
        </button>

        <a :href="REPO_URL" target="_blank" rel="noreferrer" class="icon-pill">
          GitHub ↗
        </a>
      </div>
    </header>

    <div class="layout">
      <!-- SIDEBAR -->
      <aside class="sidebar" :class="{ open: sidebarOpen }">
        <div class="side-group">
          <div class="side-heading">Panduan</div>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'beranda' }"
            @click="navigate('beranda')"
          >
            <span>Ringkasan Proyek</span>
          </button>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'memulai' }"
            @click="navigate('memulai')"
          >
            <span>Memulai &amp; Sampel</span>
          </button>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'arsitektur' }"
            @click="navigate('arsitektur')"
          >
            <span>Arsitektur Clean-Room</span>
          </button>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'kustomisasi' }"
            @click="navigate('kustomisasi')"
          >
            <span>Tema Hutan &amp; Keymap</span>
          </button>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'editor' }"
            @click="navigate('editor')"
          >
            <span>Arsitektur CodeEditor</span>
          </button>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'rilis' }"
            @click="navigate('rilis')"
          >
            <span>Rilis {{ RELEASE_TAG }} &amp; Lisensi</span>
          </button>
        </div>

        <div class="side-group">
          <div class="side-heading">Katalog (49)</div>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'katalog' && categoryFilter === 'all' }"
            @click="openCategory('all')"
          >
            <span>Semua Komponen</span>
            <span class="side-count">49</span>
          </button>
          <button
            v-for="cat in CATEGORIES"
            :key="cat.slug"
            type="button"
            class="side-link"
            :class="{ active: route === 'katalog' && categoryFilter === cat.slug }"
            @click="openCategory(cat.slug)"
          >
            <span>{{ cat.title }}</span>
            <span class="side-count">{{ cat.count }}</span>
          </button>
        </div>

        <div v-for="cat in CATEGORIES" :key="`nav-${cat.slug}`" class="side-group">
          <div class="side-heading">{{ cat.title }}</div>
          <button
            v-for="comp in COMPONENTS.filter((c) => c.categorySlug === cat.slug)"
            :key="comp.slug"
            type="button"
            class="side-link"
            :class="{ active: route === `komponen/${comp.slug}` }"
            @click="navigate(`komponen/${comp.slug}`)"
          >
            <span>{{ comp.name }}</span>
          </button>
        </div>
      </aside>

      <!-- MAIN CONTENT -->
      <main class="main-content">
        <!-- COMPONENT DETAIL -->
        <ComponentDetail
          v-if="selectedComponent"
          :component="selectedComponent"
          @open="(slug) => navigate(`komponen/${slug}`)"
          @filter-category="(cat) => openCategory(cat)"
        />

        <!-- GUIDES -->
        <GuidesSection
          v-else-if="['memulai', 'arsitektur', 'kustomisasi', 'editor', 'rilis'].includes(route)"
          :section="route"
          @navigate="(dest) => navigate(dest)"
        />

        <!-- KATALOG 49 KOMPONEN -->
        <div v-else-if="route === 'katalog'">
          <div style="margin-bottom: 16px">
            <h1 style="margin: 0 0 6px; font-size: 28px">Katalog 49 Komponen Nyawit</h1>
            <p style="margin: 0; color: var(--muted)">
              Klik <strong>&lt;/&gt; Contoh Kode</strong> untuk melihat kode Rust langsung, atau klik
              gambar/<strong>Detail &amp; API</strong> untuk dokumentasi penuh tiap komponen.
            </p>
          </div>

          <div class="filter-bar">
            <button
              type="button"
              class="filter-chip"
              :class="{ active: categoryFilter === 'all' }"
              @click="categoryFilter = 'all'"
            >
              Semua (49)
            </button>
            <button
              v-for="cat in CATEGORIES"
              :key="cat.slug"
              type="button"
              class="filter-chip"
              :class="{ active: categoryFilter === cat.slug }"
              @click="categoryFilter = cat.slug"
            >
              {{ cat.title }} ({{ cat.count }})
            </button>
          </div>

          <div v-if="filteredComponents.length === 0" class="doc-section">
            Tidak ada komponen yang cocok dengan kata kunci <strong>"{{ query }}"</strong>.
          </div>

          <div class="comp-grid">
            <ComponentCard
              v-for="comp in filteredComponents"
              :key="comp.slug"
              :component="comp"
              @open="(slug) => navigate(`komponen/${slug}`)"
            />
          </div>
        </div>

        <!-- BERANDA / LANDING -->
        <div v-else>
          <section class="hero">
            <div>
              <span class="brand-badge">Rust 1.90+ · GPUI Native · GPL-3.0-or-later</span>
              <h1>49 Komponen UI &amp; Editor Kode Rust Bertema Hutan</h1>
              <p>
                Library komponen antarmuka framework-agnostic dan mesin editor kode clean-room dengan
                <em>Rope</em>, seleksi presisi, undo/redo transaksi, syntax highlighting, tema Hutan
                Malam/Siang, serta renderer native GPUI 0.3.
              </p>
              <div class="hero-actions">
                <button type="button" class="btn-primary" @click="openCategory('all')">
                  Jelajahi 49 Komponen →
                </button>
                <button type="button" class="btn-secondary" @click="navigate('memulai')">
                  Panduan Memulai
                </button>
                <a :href="RELEASE_URL" target="_blank" rel="noreferrer" class="btn-secondary">
                  Rilis {{ RELEASE_TAG }} ↗
                </a>
              </div>
            </div>

            <div class="hero-preview">
              <img :src="`${base}previews/katalog.png`" alt="Showcase GPUI 49 Komponen Nyawit" />
            </div>
          </section>

          <section class="stats-row">
            <div class="stat-card">
              <div class="stat-value">49</div>
              <div class="stat-label">Komponen UI Teruji &amp; Terdokumentasi</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">6</div>
              <div class="stat-label">Crate Modular Clean-Room</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">114</div>
              <div class="stat-label">Unit Test Lulus + 49 Contoh Compiler</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">GPUI</div>
              <div class="stat-label">Showcase Native Interaktif + Tombol &lt;/&gt;</div>
            </div>
          </section>

          <section class="doc-section">
            <h2 style="margin-top: 0">Pasang &amp; Coba Dalam Hitungan Detik</h2>
            <p style="color: var(--muted)">
              Tambahkan crate inti ke proyek Rust Anda atau langsung jalankan aplikasi showcase
              interaktif (<code class="mono">cargo run -p nyawit-showcase</code>).
            </p>
            <CodeBlock :code="CARGO_INSTALL_TOML" lang="toml" label="Cargo.toml" />
          </section>

          <section class="doc-section">
            <div class="comp-card-head" style="margin-bottom: 14px">
              <h2 style="margin: 0">Kelompok Komponen</h2>
              <button type="button" class="mini-btn" @click="openCategory('all')">
                Lihat Semua 49 Komponen →
              </button>
            </div>
            <div class="swatch-grid">
              <div
                v-for="cat in CATEGORIES"
                :key="cat.slug"
                class="swatch-card"
                @click="openCategory(cat.slug)"
              >
                <div>
                  <div style="font-weight: 700; font-size: 14.5px">{{ cat.title }}</div>
                  <div style="font-size: 12.5px; color: var(--muted)">
                    {{ cat.count }} komponen · klik untuk buka
                  </div>
                </div>
              </div>
            </div>
          </section>
        </div>

        <footer class="footer">
          <span>
            <strong>Nyawit Editor Components</strong> · Clean-room GPL-3.0-or-later oleh Nyawit Dev
          </span>
          <span>Dibangun dengan Vue.js 3 &amp; tangkapan layar asli GPUI</span>
        </footer>
      </main>
    </div>
  </div>
</template>
