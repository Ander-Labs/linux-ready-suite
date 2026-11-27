# Diseño de privacidad

- **Local-first/offline-first:** no cuenta, nube, tracking ni telemetría en v1; no networking en procesos funcionales salvo navegación URL abierta por decisión del usuario.
- Inventario limitado al alcance de hardware/SO requerido. Nunca indexar home, documentos, navegador, credenciales, Wi-Fi PSK, llaves SSH, tokens o lista completa de archivos.
- Por defecto excluir o redactar números de serie, UUID SMBIOS, hostname, MAC, SSID, nombre de usuario, UUID de disco, ruta personal, MAC de cámara/audio y logs no pertinentes. Identificar qué campos permanecen para compatibilidad.
- Retención configurable: sesiones locales solo hasta borrar; series temporales con política/compactación; report exports solo si se solicitan. No conservar crash dump automáticamente.
- Consentimiento independiente para: monitorización continuada, prueba intensiva, audio/video streaming guiado, elevación, compartir/exportar/adjuntar evidencia, abrir enlaces y futuro envío remoto.
- Previsualizar informe con redacción y lista de campos antes de escribir/compartir; export path explícito. Redactar no elimina datos ya enviados: v1 no envía.
- Logs locales estructurados con allowlist. Identificadores de componentes pseudonimizados cuando no necesarios. Tracing spans sin valores sin filtrar.
- La UI explica permisos cuando la API los deniega; no sugiere desactivar protección ni ejecuta con sudo para “resolver”.

Revisión contra NFR y modelo de amenaza en `../security/threat-model.md`. Política local no equivale a certificación legal de privacidad; jurisdicciones/retención organizacional requieren revisión antes de Fleet.
