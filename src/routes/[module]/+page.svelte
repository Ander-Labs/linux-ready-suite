<script lang="ts">
  import { page } from '$app/state';
  import { Activity, ArrowUpRight, ClipboardList, Cpu, Database, Gauge, HardDrive, Monitor, ShieldCheck } from '@lucide/svelte';
  const modules = {
    discover: { title: 'Discover', description: 'Hardware and software inventory', icon: Cpu },
    diagnose: { title: 'Diagnose', description: 'Metrics and explainable hypotheses', icon: Activity },
    compatibility: { title: 'Compatibility', description: 'Compatibility across Linux distributions', icon: ShieldCheck },
    migration: { title: 'Migration', description: 'Local migration planning', icon: ArrowUpRight },
    'benchmark-lab': { title: 'Benchmark Lab', description: 'Bounded performance tests', icon: Gauge },
    technician: { title: 'Technician', description: 'Technician tools', icon: ClipboardList },
    history: { title: 'History', description: 'Previous local sessions', icon: Database },
    reports: { title: 'Reports', description: 'Local reports', icon: HardDrive },
    settings: { title: 'Settings', description: 'Application preferences', icon: Monitor }
  } as const;
  let module = $derived(modules[page.params.module as keyof typeof modules]);
</script>
<svelte:head><title>{module?.title ?? 'Module'} · LinuxReady Suite</title></svelte:head>
<div class="content">
  {#if module}
    <div class="eyebrow">LINUXREADY SUITE</div><h1>{module.title}</h1><p class="route-description">{module.description}</p>
    <section class="module-placeholder" aria-live="polite"><span class="large-icon"><module.icon size={24}/></span><h2>Module unavailable</h2><p>This section is prepared for the next implementation phase. No device data has been collected here.</p><span class="state">Not implemented</span></section>
  {:else}
    <h1>Page not found</h1><p>The requested section does not exist.</p>
  {/if}
</div>
