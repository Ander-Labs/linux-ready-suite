# Frontend y librerías visuales

Svelte 5/SvelteKit 2+adapter-static ya está instalado/configurado. Tauri static bundle no SSR: mantener SPA/fallback; cargar Tauri APIs solo en runtime de webview y no dentro de prerender build. Evitar API/estado de negocio en Svelte; DTO/commands generated and schema version checked. `invoke` only for commands, events for task progress; cancel and unlisten on route disposal. TypeScript strict; map domain availability to accessible state.

## Gráficos

- **LayerChart** (Svelte native/Layer Cake heritage) candidate for small time-series, likely good Svelte integration; docs show Svelte examples and design-system adapters but release and Svelte 5 compatibility need lock-level verification. [Documentation](https://layerchart.com/), [repo](https://github.com/techniq/layerchart).
- **Apache ECharts** via `echarts` is mature rich visualization, canvas/SVG performance features and Apache-2.0, but Svelte wrapper compatibility is third-party and accessibility bundle cost needs measurement. Import only chart types needed. [repo/license](https://github.com/apache/echarts).
- **Chart.js** candidate compact classic canvas but Svelte wrappers independently maintained; verify keyboard/accessibility/data table and Svelte 5 support before decision. [official](https://www.chartjs.org/).

**Propuesta:** first prototype with LayerChart for native Svelte; keep UI abstraction to permit replacement, export underlying accessible table and text summary. ECharts only if measured dataset/interaction needs exceed native charts. Versions, bundle size and a11y performance not yet validated; no dependency added.

Tailwind 4 oficial targets Chrome 111/Safari 16.4/Firefox 128; profile actual Tauri WebView2/WebKit on minimum supported Windows/macOS/Linux before selecting styles that require modern CSS. Version 4 is compatible with Svelte 5 via shadcn-svelte's documented path but is not currently in the repo.

Tailwind CSS 4 and shadcn-svelte remain approved stack; research current integration compatibility before phase 1 and avoid copying component code without retaining license notices. No screen implementation in Fase 0.
