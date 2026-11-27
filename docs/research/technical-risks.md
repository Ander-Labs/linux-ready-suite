# Registro de riesgos técnicos

| Riesgo | Severidad/prob. inicial | Señal/mitigación | Estado |
|---|---|---|---|
| WSL devuelve contexto virtual y sin sensores físicos | alto/cierto en entorno actual | detect WSL; no publicitar hardware; hardware bare-metal lab | SUPPORTED |
| Sensores varían por vendor/kernel/driver/permisos | alto/alto | capability availability + adapters, fallos parciales, fixture matrix | SUPPORTED |
| SMART no pasa controladores USB/RAID | medio/alto | transport-specific, no inferir salud, permiso status | UNKNOWN per device |
| Compatibilidad universal es imposible de certificar desde IDs genéricos | alto/alto | evidence scope, unknowns, reglas exactas y expiración | PROPOSED |
| APIs Apple sensores/firmware restrictivas/cambiantes | alto/medio | no prometer, macOS validation track | UNKNOWN |
| Dependencias C/FFI/driver amplían supply chain y packaging | alto/medio | minimize crates, pin features/licenses, SBOM; libsqlite3 C, libusb/libudev native | SUPPORTED |
| Benchmark inconsistente/thermal stress | alto/medio | bounded load, consent, thermal abort, metadata and repeat protocol | PROPOSED |
| IPC/archivo import abre ejecución o path traversal | alto/medio | no shell, parser quotas, capabilities and security review | PROPOSED |
| Catálogo puede caducar o recibir poison | alto/medio | signatures, release review, rollback, scope and unknown fallback | PROPOSED |
| Cambios de dependencia/versions actuales son volátiles | medio/medio | pin exacto, Renovate/review process, lockfiles, advisories | PROPOSED |
| `.git` vacío impide change review/history | alto/cierto ahora | bloqueo de proceso; no init automático; reanudar tras crear repo válido | BLOCKED |
| falta hardware físico para matrix multiOS | alto/cierto en Fase 0 | document as open; VM/CI only compile evidence | BLOCKED for functional verification |

Riesgo de “falsa certeza” de producto es prioritario: salida por dimensión, mensajes de limitaciones y gate por bloqueantes; sin puntaje opaco.
