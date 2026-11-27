# Política de evidencia

| Tier | Evidencia | Uso de salida |
|---|---|---|
| A | Certificación/lista oficial del fabricante, distro o programa de certificación con modelo, OS/versión y estado exactos | Puede sustentar VERIFIED dentro de ese scope y vigencia |
| B | Documentación oficial de kernel/driver/vendor y soporte de IDs/modelos | sustenta compatibilidad probable, no prueba de funcionamiento end-to-end |
| C | Prueba local repetible del equipo, Live Probe con acciones funcionales y metadata verificable | VERIFIED local para capacidades y versión probadas; no universaliza |
| D | Reporte comunitario con hardware IDs/OS/kernel/fecha/método | signal probable/riesgo; contar duplicados y sesgo |
| E | Inferencia/modelo heurístico o familia similar | nunca VERIFIED; indicar premisa y confianza |

Registro de evidencia: URL, autoridad/editor, fecha de acceso y versión, scope exacto, checksum/document version, licencia/redistribución, fecha de publicación/actualización si visible, método de obtención, expiración/revisión y límites. Evidencia local registra API/versión y resultado, sin fabricar firma de la máquina.

Una importación firmada significa bytes originados en identidad de firma, no que quien la produjo verificó el contenido ni que medidor fuera honesto. Integridad hash detecta modificación relativa al hash confiado; no certifica hardware. Redacción puede eliminar serial/hostname sin invalidar interpretaciones si conserva identificadores necesarios.
