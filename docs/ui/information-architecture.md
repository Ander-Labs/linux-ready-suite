# Arquitectura de información

Navegación lateral principal: Overview, Discover, Diagnose, Compatibility, Migration, Benchmark Lab, Technician (role/advanced), History, Reports, Settings. Global header tiene device/session selector, entorno label (Native/Live/VM/WSL), status online/offline; alerts no se apilan sin contexto.

```mermaid
flowchart TD
  A[Overview: readiness + evidence state] --> D[Discover: hardware/software inventory]
  A --> C[Compatibility: target distro + explanation]
  A --> M[Migration: planner + Live Probe]
  A --> G[Diagnose: metrics/hypotheses]
  A --> B[Benchmark Lab: consent + runs]
  D --> H[History and compare]
  G --> H
  B --> H
  H --> R[Reports and export]
  T[Technician CLI/profiles] --> R
```

Overview prioritiza estado y desconocidos/bloqueantes, no score único; usar badges de evidencia. Discover tabula secciones collapsible por categoría; Diagnose charts con ventana temporal y source/freshness; Compatibility selector distro/version/arch, resultado en dimensiones y evidencia; Migration checklist con owner/riesgo; Benchmark muestra límites/consentimiento antes de Start; Technician rutas simples de profiles/output; History compara sesiones equivalentes; Reports preview/redaction; Settings local retention/locale/theme/consent/export.

Beginner mode presenta lenguaje común y pasos; expert mode expone IDs, kernel, driver, origen bruto, freshness y errores. Spanish/English completas; `messageKey` interfaz no concatena mensajes. Claro/oscuro y prefers contrast. Keyboard, focus management, semantic table headers, charts text alternatives and data table, no color-only state. Reducir animación y UI updates batched. List virtualization solo si perfiles de hardware demuestran necesario.
