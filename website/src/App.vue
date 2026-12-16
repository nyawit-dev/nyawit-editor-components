<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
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
  if (e.key === 'Escape') sidebarOpen.value = false
}

watch(sidebarOpen, (open) => {
  document.body.style.overflow = open ? 'hidden' : ''
})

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
      <div class="topbar-left">
        <button
          type="button"
          class="mobile-menu-btn"
          :aria-expanded="sidebarOpen"
          aria-label="Buka menu navigasi"
          @click="sidebarOpen = !sidebarOpen"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h10" /></svg>
        </button>
        <button type="button" class="brand" @click="navigate('beranda')">
          <span class="brand-mark" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M20 4C11 4 5 10 5 19c9 0 15-6 15-15Z" /><path d="M5 19c2.5-4 6-7.5 10-9.5" stroke="var(--accent-fg)" stroke-width="1.8" stroke-linecap="round" fill="none" /></svg>
          </span>
          <span class="brand-text">Nyawit Editor</span>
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
          67 Komponen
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
          Kustomisasi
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
          <span class="search-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="7" /><path d="m20 20-3.8-3.8" /></svg></span>
          <input
            ref="searchInput"
            v-model="query"
            type="search"
            class="search-input"
            placeholder="Cari komponen..." aria-label="Cari komponen"
            @input="onSearchInput"
          />
          <span class="search-kbd mono">Ctrl K</span>
        </div>

        <button
          type="button"
          class="icon-pill"
          :aria-label="theme === 'dark' ? 'Ganti ke tema Hutan Siang' : 'Ganti ke tema Hutan Malam'"
          @click="toggleTheme"
        >
          <svg v-if="theme === 'dark'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="4" /><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" /></svg>
          <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z" /></svg>
          <span class="pill-text">{{ theme === 'dark' ? 'Siang' : 'Malam' }}</span>
        </button>

        <a :href="REPO_URL" target="_blank" rel="noreferrer" class="icon-pill" aria-label="Repositori GitHub">
          <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.55v-2.15c-3.2.7-3.87-1.36-3.87-1.36-.52-1.33-1.28-1.68-1.28-1.68-1.04-.71.08-.7.08-.7 1.15.08 1.76 1.19 1.76 1.19 1.03 1.76 2.69 1.25 3.35.96.1-.75.4-1.25.72-1.54-2.55-.29-5.23-1.28-5.23-5.68 0-1.26.45-2.28 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.1 11.1 0 0 1 5.8 0c2.21-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.83 1.19 3.09 0 4.41-2.69 5.38-5.25 1.28.41 1.06 1.03v3.04c0 .3.2.67.8.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z" /></svg>
          <span class="pill-text">GitHub</span>
        </a>
      </div>
    </header>

    <button
      type="button"
      class="sidebar-scrim"
      :class="{ show: sidebarOpen }"
      aria-label="Tutup menu navigasi"
      tabindex="-1"
      @click="sidebarOpen = false"
    />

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
            <span>Kustomisasi, Scale &amp; Tema</span>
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
          <div class="side-heading">Katalog (67)</div>
          <button
            type="button"
            class="side-link"
            :class="{ active: route === 'katalog' && categoryFilter === 'all' }"
            @click="openCategory('all')"
          >
            <span>Semua Komponen</span>
            <span class="side-count">67</span>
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

        <!-- KATALOG 67 KOMPONEN -->
        <div v-else-if="route === 'katalog'">
          <div>
            <h1 class="page-title">Katalog 67 Komponen Nyawit</h1>
            <p class="page-lead">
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
              Semua (67)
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
              <h1>67 Komponen UI &amp; Editor Kode Rust <span class="grad">Bertema Hutan</span></h1>
              <p>
                Library komponen antarmuka framework-agnostic dan mesin editor kode clean-room dengan
                <em>Rope</em>, seleksi presisi, undo/redo transaksi, syntax highlighting, kustomisasi
                per-komponen dinamis ala Material 3, scale visual &amp; density ala Compose, tema
                Hutan Malam/Siang, serta renderer native GPUI 0.3.
              </p>
              <div class="hero-actions">
                <button type="button" class="btn-primary" @click="openCategory('all')">
                  Jelajahi 67 Komponen →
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
              <img :src="`${base}previews/katalog.png`" alt="Showcase GPUI 67 Komponen Nyawit" />
            </div>
          </section>

          <section class="stats-row">
            <div class="stat-card">
              <div class="stat-value">67</div>
              <div class="stat-label">Komponen UI Teruji &amp; Terdokumentasi</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">6</div>
              <div class="stat-label">Crate Modular Clean-Room</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">127</div>
              <div class="stat-label">Unit Test Lulus + 67 Contoh Compiler</div>
            </div>
            <div class="stat-card">
              <div class="stat-value">GPUI</div>
              <div class="stat-label">Showcase Native Interaktif Kustomisasi &amp; Scale</div>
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
                Lihat Semua 67 Komponen →
              </button>
            </div>
            <div class="swatch-grid">
              <button
                v-for="cat in CATEGORIES"
                :key="cat.slug"
                type="button"
                class="swatch-card"
                @click="openCategory(cat.slug)"
              >
                <span class="swatch-text">
                  <span style="display: block; font-weight: 700; font-size: 14.5px">{{ cat.title }}</span>
                  <span style="display: block; font-size: 12.5px; color: var(--muted)">
                    {{ cat.count }} komponen · klik untuk buka
                  </span>
                </span>
              </button>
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
