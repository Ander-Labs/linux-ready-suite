<script lang="ts">
  import { Activity, ArrowUpRight, ClipboardList, Cpu, Database, Gauge, HardDrive, Monitor, ShieldCheck, Sparkles } from '@lucide/svelte';
  import { getAppMetadata, setLocale as persistLocale, type AppMetadata, type ResultEnvelope } from '$lib/ipc';
  import { onMount } from 'svelte';
  import { Button } from '$lib/components/ui/button/index.js';

  type UiLocale = 'es' | 'en';
  let locale = $state<UiLocale>('es');
  let metadata = $state<ResultEnvelope<AppMetadata> | null>(null);
  let loading = $state(true);
  let loadError = $state(false);
  const copy = {
    es: { overline:'CENTRO DE CONTROL', title:'Overview', subtitle:'Tu espacio de trabajo local para evaluar la preparación de Linux.', readiness:'Preparación del sistema', noData:'Aún no hay una evaluación disponible', honest:'LinuxReady Suite todavía no ha recopilado información de este equipo.', start:'Discover aún no está disponible', state:'Módulo en preparación', overview:'Resumen del sistema', activity:'Actividad reciente', empty:'Las sesiones y observaciones aparecerán aquí cuando un módulo esté disponible.', modules:'Módulos', modulesHint:'Base de navegación preparada para las siguientes fases', discover:'Inventario de hardware y software', diagnose:'Métricas e hipótesis explicables', compatibility:'Compatibilidad con distribuciones', migration:'Planificación de migración', benchmark:'Pruebas de rendimiento seguras', technician:'Herramientas para técnicos', history:'Sesiones anteriores', reports:'Informes locales', settings:'Preferencias de la aplicación', error:'No se pudo consultar la aplicación. La interfaz sigue disponible.', local:'Datos locales, bajo tu control', noMetrics:'Sin datos recopilados', availability:'Disponibilidad' },
    en: { overline:'CONTROL CENTER', title:'Overview', subtitle:'Your local workspace for evaluating Linux readiness.', readiness:'System readiness', noData:'No assessment is available yet', honest:'LinuxReady Suite has not collected information about this device.', start:'Discover is not available yet', state:'Module in preparation', overview:'System overview', activity:'Recent activity', empty:'Sessions and observations will appear here when a module is available.', modules:'Modules', modulesHint:'Navigation foundation for upcoming phases', discover:'Hardware and software inventory', diagnose:'Metrics and explainable hypotheses', compatibility:'Distribution compatibility', migration:'Migration planning', benchmark:'Safe performance tests', technician:'Technician tools', history:'Previous sessions', reports:'Local reports', settings:'Application preferences', error:'Could not query the application. The interface is still available.', local:'Local data, under your control', noMetrics:'No data collected', availability:'Availability' }
  };
  const modules = [
    { key:'discover', icon:Cpu, route:'/discover' },{ key:'diagnose',icon:Activity,route:'/diagnose' },{key:'compatibility',icon:ShieldCheck,route:'/compatibility'},
    {key:'migration',icon:ArrowUpRight,route:'/migration'},{key:'benchmark',icon:Gauge,route:'/benchmark-lab'}, {key:'technician',icon:ClipboardList,route:'/technician'},
    {key:'history',icon:Database,route:'/history'},{key:'reports',icon:ClipboardList,route:'/reports'},{key:'settings',icon:Sparkles,route:'/settings'}
  ] as const;
  onMount(async () => {
    locale = localStorage.getItem('locale') === 'en' ? 'en' : 'es';
    try { metadata = await getAppMetadata(); }
    catch { loadError = true; }
    finally { loading = false; }
  });
  function setLocale(next: UiLocale) {
    locale = next;
    localStorage.setItem('locale', next);
    window.dispatchEvent(new Event('linuxready:locale'));
    void persistLocale(next).catch(() => { /* Browser preview has no Tauri IPC. */ });
  }
</script>

<svelte:head><title>{copy[locale].title} · LinuxReady Suite</title><meta name="description" content="LinuxReady Suite local readiness workspace" /></svelte:head>
<div class="content">
  <div class="heading"><div><div class="eyebrow">{copy[locale].overline}</div><h1>{copy[locale].title}</h1><p>{copy[locale].subtitle}</p></div><div class="heading-actions"><Button variant="outline" size="sm" onclick={() => setLocale(locale === 'es' ? 'en' : 'es')} aria-label="Change language">{locale.toUpperCase()}</Button><span class="build-tag">{#if loading}…{:else if metadata?.data}v{metadata.data.version}{:else}Local{/if}</span></div></div>
  {#if loadError}<div class="banner" role="alert"><span class="banner-icon">ⓘ</span><div><strong>{copy[locale].error}</strong></div></div>{/if}
  <section class="readiness-card" aria-labelledby="readiness-title"><div class="readiness-main"><div class="card-head"><span>{copy[locale].readiness}</span><span class="state">{copy[locale].availability}: —</span></div><div class="empty-state"><div class="empty-symbol"><Monitor size={23}/></div><div><h2 id="readiness-title">{copy[locale].noData}</h2><p>{copy[locale].honest}</p></div></div><div class="readiness-foot"><span><ShieldCheck size={14}/>{copy[locale].local}</span><span>{copy[locale].noMetrics}</span></div></div><div class="visual-placeholder" aria-hidden="true"><div class="ring"><div class="ring-core"><Sparkles size={22}/></div></div><span>—</span></div></section>
  <h2 class="section-title">{copy[locale].modules}</h2><p class="section-hint">{copy[locale].modulesHint}</p>
  <section class="cards" aria-label={copy[locale].modules}>{#each modules as item}<article class="module-card"><div class="module-top"><span class="card-icon"><item.icon size={16}/></span><span class="state">{copy[locale].state}</span></div><h3>{copy[locale][item.key]}</h3><p>{copy[locale].start}</p></article>{/each}</section>
  <section class="columns"><article class="panel"><h2>{copy[locale].overview}</h2><div class="metric-row"><span><Cpu size={16}/>{copy[locale].noMetrics}</span><span>—</span></div><div class="metric-row"><span><HardDrive size={16}/>{copy[locale].availability}</span><span>—</span></div></article><article class="panel"><h2>{copy[locale].activity}</h2><div class="empty">{copy[locale].empty}</div></article></section>
  <p class="footer-note">LinuxReady Suite {metadata?.data ? `· ${metadata.data.version}` : ''} · {copy[locale].local}</p>
</div>
