# Requisitos no funcionales y presupuestos iniciales

Son **presupuestos de diseño PROPOSED**, no garantías ni resultados medidos. Establecer baseline durante Fase 1 y aceptar valores solo con mediciones en hardware de referencia y definición de condiciones.

| Área | Presupuesto inicial | Método de medición / criterio |
|---|---|---|
| Arranque | UI usable p95 ≤ 3 s en equipo de referencia; separar tiempo de enumeración | desde lanzamiento proceso a primer overview renderizado; inventario no bloquea primer frame |
| Memoria reposo | objetivo ≤ 180 MiB RSS desktop; aislado de WebView compartido | 5 min sin tareas, registrar proceso y SO; comparar medianas |
| CPU reposo | promedio ≤ 1% de un núcleo a 60 s de ventana | después de estabilizar UI y completar lectura inicial |
| Discover | perfil base ≤ 10 s p95; lectores parciales pueden superar | por sistema, hardware y permiso; reportar tiempos por adaptador |
| Sensores | 1–2 Hz visible por defecto; 10 Hz máximo solo para modo experto validado | el backend no consulta más rápido de lo que la API soporta; contador y consumo |
| Benchmark | cada prueba ≤ 60 s por defecto, secuencia total cancelable | metadatos de versión, carga, temperatura, energía, throttling y varianza |
| Instalador | presupuesto inicial < 150 MiB comprimido por plataforma, sin runtime de sensores extra | release limpia, por arquitectura; separar bundles de firmware/catálogos |
| DB | < 100 MiB/año en perfil normal; rotación de métricas | perfil definido, frecuencia y sensores contados; series agregadas y retención |
| Cancelación | ≤ 1 s para lectores cooperativos; tope de espera documentado para API sin cancelación | pruebas de cancelación por adapter y cierre seguro |
| Recuperación | DB recuperable tras cierre abrupto con integridad y backup | prueba de crash en copia aislada, integridad SQLite y migraciones |
| Seguridad | cero comandos interpolados; sin escritura fuera de app data salvo selector explícito | análisis de flujo, pruebas de límites, review de capacidades Tauri y SBOM |
| Accesibilidad | WCAG 2.2 AA como objetivo web relevante, navegación 100% teclado | revisión automatizada y manual, lector de pantalla en SO objetivo |
| Portabilidad | build por target, más ejecución funcional en VM y hardware real | ver `../testing/hardware-validation-matrix.md` |

Estos umbrales requieren baselines versionados y no pueden usarse para comparar SO si el hardware/firmware/condiciones divergen.
