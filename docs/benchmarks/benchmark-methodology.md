# Metodología de Benchmark Lab

**Propuesta; no se ejecutaron pruebas.** Sin ranking general; cada resultado se contextualiza, etiqueta versión y se compara solo con protocolo equivalente.

## Contrato de prueba

Un caso contiene test id/revisión, propósito, input determinista/seed, parámetros y límites, duración máxima, scope (CPU/mem/storage/GPU), instrucciones, mediciones previas/post, warmup/iterations, result unit, comparabilidad, límites térmicos y condición de aborto. Registrar app build, OS/distro/kernel, architecture/ISA, CPU topology visible, RAM, GPU driver, storage model class (redact serial), energy source/power plan si available, idle baseline, ambient unknown, temperatures/load before/after, background load, compiler/test binary and flags.

| Grupo | Diseño seguro inicial |
|---|---|
| CPU mono/multihilo | aritmética/integer/floating-point fixed work units; control affinity opcional; thread caps; no cargar sin límite |
| Memoria BW/latencia | buffers acotados ≤ min(25% available RAM, 512 MiB), evitar swap; warm-up, repeated iterations |
| Storage | solo archivo de prueba temporal de tamaño/ubicación explícitos; no raw block writes, no destructive fill; max I/O ≤ 256 MiB run inicial |
| compresión/hash | dataset generado local determinista, sin archivos personales; memory and time quotas |
| GPU | posponer hasta backend/driver coverage y compile kernels audited; user opt-in, watchdog/timeout; no stress stability torture |
| energía | solo si fuente calibrada/API robusta; registrar provenance/resolution; no comparar si sensor unavailable |

## Operación

Pedir consentimiento para CPU/GPU/storage-intensive separadamente; avisar calor/ventilador/carga; normal stop y aborts de thermal signals cuando disponibles; cancelar cooperativamente. No suspender seguridad térmica ni alterar power profiles. Cualquier API no cancelable debe tener operación corta y supervisión. No correr concurrente con diagnóstico high-frequency.

## Reproducibilidad y análisis

3–5 iteraciones iniciales, mediana y dispersión, calentamiento declarado, score derived con fórmula versionada; guardar métricas raw. No mezclar valores de distinto suite/test revision ni extrapolar rendimiento general. Cross-OS diferencia compilador, scheduler, firmware/power plan y driver; comparaciones requieren mismo hardware/build/test and condition metadata. Histórico difiere de ranking comunitario; no publicar por defecto.

## Seguridad/validez

Reject external path, input archive, raw device/unsafe benchmark definitions. Quotas memory/time/threads/storage, watchdog, cleanup on cancel/crash, report cleanup status. Tests unit/property verify determinism and quotas with simulated clock; VM tests validate lifecycle, hardware validate thermal/peripheral realities. Ver NFR/test strategy.
