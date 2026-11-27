# Especificación funcional

**Estado:** PROPOSED, sujeto a aprobación del cierre de Fase 0. El modelo de observación y evidencia se detalla en `../architecture/ipc-contracts.md` y el motor de compatibilidad en `../compatibility/compatibility-engine.md`.

## Actores

- Principiante que quiere entender si su equipo sirve para Linux y qué probar antes de migrar.
- Usuario avanzado que inspecciona dispositivo, sensores y sistemas.
- Técnico que ejecuta sesiones repetibles, guarda evidencias y entrega informe.
- Administrador organizacional futuro que compara inventarios bajo consentimiento.

## Flujos principales

1. **Explorar:** identificar SO y contexto virtual → enumerar clases disponibles → mostrar fuente, momento, condición y cobertura por campo → exportar inventario local.
2. **Diagnosticar:** solicitar perfil de lectura → recoger métricas con intervalo y límites configurados → mostrar observaciones separadas de hipótesis → permitir cancelar → guardar sesión si el usuario lo desea.
3. **Evaluar compatibilidad:** seleccionar distro/versión/arquitectura/perfil de uso → aplicar reglas deterministas versionadas a evidencias → exponer bloqueantes, riesgos, desconocidos y explicación → permitir offline.
4. **Planificar migración:** revisar aplicaciones, almacenamiento/arranque y preferencias → proponer alternativas y checklist → guiar respaldo/Live Probe → no alterar particiones, firmware o controladores.
5. **Probar Live:** crear una sesión exportable → ejecutar el probe en Linux Live → verificar periféricos mediante acciones guiadas → importar resultados al Desktop → comparar evidencia sin tratar el fichero como certificación.
6. **Benchmark:** mostrar objetivo, carga, temperatura/energía disponibles, duración y límites → pedir consentimiento → ejecutar pruebas acotadas y cancelables → guardar metadatos y explicar comparabilidad.
7. **Técnico:** seleccionar perfil explícito → ejecutar lote acotado → revisar errores parciales → exportar JSON/CSV/HTML; PDF sigue sujeto a ADR de accesibilidad, licencias y tamaño.

## Módulos y alcance funcional inicial

Discover, Diagnose, Compatibility, Migration, Benchmark Lab, Technician, History, Reports y Settings corresponden a las áreas definidas por producto. Cada lector debe poder degradarse de forma parcial: una clase no disponible no cancela el resto. El catálogo de descubrimiento y límites está en `module-catalog.md`.

## Reglas de producto

- Una observación se acompaña de origen, instante, plataforma/versión, estado de disponibilidad y limitación conocida.
- `UNKNOWN` no equivale a fallo ni compatibilidad; no se convierten campos ausentes en cero.
- La interfaz distinguirá evidencia local, fuente oficial, reporte comunitario e inferencia.
- Funciones de red, telemetría, cuentas y carga remota no están en la primera versión.
- Toda operación potencialmente intensa tiene consentimiento, duración/carga máxima configurada, progreso y cancelación.
- Ningún flujo automatiza cambios de arranque, particionado, controladores, firmware ni mitigaciones de seguridad.

## Diagnostic Intelligence Engine

Cada resultado usa tres clases de afirmación, nunca el mismo badge:

- **Observación:** dato medido o encontrado, con fuente/timestamp/unidad/estado de disponibilidad; no interpreta causalidad.
- **Hipótesis:** correlación entre observaciones con rule/version, inputs exactos, ventana de tiempo, severidad, confianza cualitativa y explicaciones alternativas; no se presenta como diagnosis confirmada.
- **Problema confirmado:** regla determinista bajo condición documentada o condición funcional repetida; registrar método/alcance/fecha y criterio de confirmación. El usuario/técnico puede marcar revisión manual, que se conserva como juicio humano separado.

Reglas de V1 serán deterministas y legibles, abstienen cuando inputs faltan o son obsoletos, separan severidad de confianza y no usan porcentaje de probabilidad sin calibración. Por ejemplo, alerta de temperatura necesita sensor identificado, unidad/fuente, umbral confiable del fabricante/driver y duración; un número aislado no confirma thermal damage. Las salidas no ejecutan remediación. Una recomendación incluye acción segura, reversibilidad, requisitos, evidencia, riesgo y enlace oficial; pasos destructivos/protegidos se excluyen.

## Fuera de alcance Fase 1

Detección funcional completa, reglas de compatibilidad de producción, helper privilegiado, servicios remotos, plugins ejecutables, sincronización en nube, cambios del sistema y decisión definitiva de licencia.
