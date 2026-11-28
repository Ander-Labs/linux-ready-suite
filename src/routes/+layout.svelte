<script lang="ts">
  import './app.css';
  import { onMount } from 'svelte';
  import { ModeWatcher, userPrefersMode, setMode } from 'mode-watcher';
  let { children } = $props();
  let locale = $state<'es'|'en'>('es');
  onMount(() => { locale = localStorage.getItem('locale') === 'en' ? 'en' : 'es'; window.addEventListener('linuxready:locale', () => { locale = localStorage.getItem('locale') === 'en' ? 'en' : 'es'; }); });
  const labels = { es: { workspace:'ESPACIO DE TRABAJO', local:'Modo local', offline:'Sin conexión', overview:'Resumen', discover:'Inventario', diagnose:'Diagnóstico', compatibility:'Compatibilidad', migration:'Migración', benchmark:'Pruebas', technician:'Técnico', history:'Historial', reports:'Informes', settings:'Preferencias' }, en: { workspace:'WORKSPACE', local:'Local mode', offline:'Offline', overview:'Overview', discover:'Discover', diagnose:'Diagnose', compatibility:'Compatibility', migration:'Migration', benchmark:'Benchmark Lab', technician:'Technician', history:'History', reports:'Reports', settings:'Settings' } };
  function toggleTheme() {
    setMode(userPrefersMode.current === 'dark' ? 'light' : userPrefersMode.current === 'light' ? 'system' : 'dark');
  }
</script>

<div class="app-shell">
  <aside class="sidebar">
    <a class="brand" href="/" aria-label="LinuxReady Suite inicio"><span class="brand-mark">L</span><span>LinuxReady <small>SUITE</small></span></a>
    <div class="nav-label">{labels[locale].workspace}</div>
    <nav aria-label="Navegación principal">
      <a class="nav-item active" href="/"><span>◫</span> {labels[locale].overview}</a>
      <a class="nav-item" href="/discover"><span>⌕</span> {labels[locale].discover}</a>
      <a class="nav-item" href="/diagnose"><span>⌁</span> {labels[locale].diagnose}</a>
      <a class="nav-item" href="/compatibility"><span>◇</span> {labels[locale].compatibility}</a>
      <a class="nav-item" href="/migration"><span>↗</span> {labels[locale].migration}</a>
      <a class="nav-item" href="/benchmark-lab"><span>⌁</span> {labels[locale].benchmark}</a>
      <a class="nav-item" href="/technician"><span>▤</span> {labels[locale].technician}</a>
      <a class="nav-item" href="/history"><span>◷</span> {labels[locale].history}</a>
      <a class="nav-item" href="/reports"><span>▧</span> {labels[locale].reports}</a>
      <a class="nav-item" href="/settings"><span>⚙</span> {labels[locale].settings}</a>
    </nav>
    <div class="sidebar-bottom"><div class="status-dot"></div><span>{labels[locale].local}</span><span class="offline">{labels[locale].offline}</span></div>
  </aside>
  <main class="main-area">
    <header class="topbar"><div class="crumb">LinuxReady Suite <span>/</span> Overview</div><div class="top-actions"><span class="env-pill">◉ &nbsp;Entorno local</span><button class="theme-button" onclick={toggleTheme} aria-label="Change theme">{userPrefersMode.current === 'dark' ? '☼' : userPrefersMode.current === 'system' ? '◐' : '☾'}</button><div class="avatar">A</div></div></header>
    {@render children()}
  </main>
</div>
<ModeWatcher />

