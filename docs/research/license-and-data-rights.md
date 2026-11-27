# Licencias de código y derechos de datos

**Estado:** decisión de licencia pendiente de aprobación. Consulta documental: 2026-11-26. La visibilidad pública o posibilidad de descargar un archivo no equivale a permiso para copiar, transformar, republicar o redistribuirlo. Revisar derechos por cada versión y artefacto antes de incluir datos externos.

## Código, contenido y assets son carriles separados

| Elemento | Política propuesta |
|---|---|
| Código propio | Preferencia del propietario: `MIT OR Apache-2.0`, pendiente aprobación explícita. Mantener encabezados, archivos de licencia, contribuciones y SPDX consistentes. No implicar que cubre catálogos/firmware de terceros. |
| Dependencias | Mantener licencia exacta del paquete/transitivos y avisos/notices requeridos; la licencia de la aplicación no reemplaza la licencia de cada dependencia. Usar inventario de dependencias por artefacto y SBOM. |
| UI y fuentes | Auditar licencia de shadcn-svelte, componentes/adaptaciones, snippets, fuentes web/archivo y CSS. La salida generada/copied source puede no tener el mismo tratamiento que el paquete base. Registrar procedencia. |
| Iconos/logos | Evitar logos de productos/distros como si fueran propios. Validar licencia de cada set y reglas de marca; incluir atribución cuando aplique. |
| Documentación | Decisión independiente, propuesta CC BY 4.0 u otra licencia explícita, solo con aprobación. No sublicenciar contenido citado ni copiar documentación oficial extensa. |
| Catálogo propio | Reglas redactadas por Ander Labs desde evidencia trazable; conservar autoría, fuentes, método, fecha, hash/versión y avisos de origen. El carácter factual de un ID no resuelve derechos de compilación/base de datos en todas las jurisdicciones. |
| Fuentes externas | Inicio seguro: referencias directas con URL, autoridad, alcance, versión/fecha y estado; consulta manual o API aprobada. No copiar tablas/datasets masivos hasta confirmar términos. |
| Firmware/driver binario | No descargar, empaquetar, modificar ni redistribuir. Mostrar referencias al vendor/upstream/LVFS y estado de fuente; firmware tiene condiciones individuales. |

## Revisión por fuente

| Fuente | Evidencia encontrada y clasificación | Uso permitido sin otra aprobación / alternativa |
|---|---|---|
| Ubuntu Certified Hardware | El catálogo afirma pruebas oficiales por modelo/configuración y OS. Existe documentación de Hardware API/OpenAPI que diferencia Certified, Not Seen, Related Certified y Certified Image. **SUPPORTED** para existencia/semántica del servicio; derecho de bulk republication y uso de marcas **UNKNOWN**. | Enlace a página de búsqueda y registrar lo que usuario consultó localmente; evaluar consulta puntual mediante API oficial, términos, límites y atribución. No espejo ni scraping en masa hasta autorización. |
| Linux Hardware Database / hw-probe | Proyecto público comunitario; `hw-probe` comparte probes/logs en URLs permanentes. Repositorio de herramienta y política del servicio/datos son carriles distintos; licencia del repo no concede licencia del dataset/entradas de usuarios. Condiciones exactas de reutilización y automatización **UNKNOWN** en esta pasada. | Referenciar páginas; jamás subir probe automáticamente. Para futuro solicitar terms/API/export/licencia a mantenedores y respetar privacidad de usuarios. Usar evidencias propias anonimizadas con consentimiento. |
| PCI IDs | Página upstream declara que contenido y generated files pueden distribuirse bajo GPL v2-or-later **o** BSD 3-Clause. **SUPPORTED** por declaración del mantenedor. Debe escoger y cumplir una opción, guardar snapshot/version/notice; la licencia de la lista no licencia los logos/marcas ni prueba soporte Linux. | Puede empaquetarse tras elegir licencia y obligaciones, mantener notice y fuente/version. Opción simple F1: almacenar IDs numéricos propios y resolver nombres vía OS/upstream sin bundle hasta validar. |
| USB IDs | `usb.ids` procedente de usbutils/maintainer; distribución upstream/distro reporta alternativas GPL-2.0-or-later o BSD 3-Clause. Se debe verificar el encabezado/notice del snapshot exacto elegido; **SUPPORTED con verificación por versión pendiente**. | Empaquetar solo tras fijar fuente/tag y cumplir opción/notice; preferir IDs y nombres de udev/OS hasta cerrar auditoría. |
| LVFS metadata | Docs describen `metadata_license` (frecuentemente CC0 para metainfo) y condiciones separadas para firmware. El upload agreement autoriza LVFS a redistribuir firmware bajo sus propias condiciones, no licencia universalmente para terceros. | No redistribuir metadata/firmware en Fase 1. Referenciar página de dispositivo y API documentada autorizada; si se consume metadata, fijar licencia por componente/remote y términos de API. |
| fwupd | Código `LGPL-2.1-or-later`; metadata/quirks/assets tienen licencias propias según fichero. La licencia del daemon no se extiende automáticamente a repositorio LVFS. | Integrar/ejecutar componente requiere evaluación de linking, notices y permisos; preferir lectura D-Bus de fwupd instalado como adapter futuro y no copiar sus bases sin revisión específica. |
| Fabricantes de hardware/controladores | Docs, fichas, logos, datasheets y firmware tienen licencias/ToS por proveedor; la fuente oficial no es automáticamente open data. | Guardar enlace, cita factual breve y paráfrasis propia; no copiar imágenes, tablas ni descargar firmware. Consulta por API/permiso cuando corresponda. |
| Distro catalogs/docs | Debian/Fedora/Mint/openSUSE publican documentos bajo políticas/licencias que varían entre código, wiki, marcas, screenshots, paquetes y páginas. Licencia de documentación no necesariamente cubre dataset derivado. | Apuntar a documentos por versión; mantener reglas propias con alcance/fuente y proceso editorial. Confirmar licencia específica antes de incorporar textos/datasets. |

## Ingestión y gobernanza

- Registro de evidencia incluye URL exacta, editor, fecha de consulta/publicación, versión/scope, método de consulta, licencia/ToS, si permite almacenamiento, derivación y redistribución, checksum de snapshot autorizado y caducidad/revisión.
- Para fuente sin derechos claros: enlazar; consultas puntuales dentro de términos; permitir importación local iniciada por el usuario; guardar solo metadata mínima que LinuxReady genere; no cachear/replicar contenido.
- No usar scrapers indiscriminados ni evadir límites, login, robots o controls. Cualquier sincronización futura usa API/feed oficial y terms revisados.
- La firma del catálogo autentica al distribuidor bytes/reglas, no concede derechos sobre los datos ni valida por sí sola su veracidad.

## Fuentes principales

- [Ubuntu Certified](https://ubuntu.com/certified) y [semántica de Certification Status API](https://ubuntu.com/docs/hardware-api/stable/explanation/certification-status/).
- [PCI ID repository/license](https://pci-ids.ucw.cz/) (declara GPL-2-or-later o BSD-3-Clause).
- [hw-probe repo](https://github.com/linuxhw/hw-probe) y servicio [Linux Hardware](https://linux-hardware.org/); el servicio/dataset requiere terms/permission follow-up.
- [fwupd upstream](https://github.com/fwupd/fwupd) y [LVFS intro](https://lvfs.readthedocs.io/en/latest/intro.html), [metadata](https://lvfs.readthedocs.io/en/latest/metainfo.html), [vendor redistribution agreement](https://lvfs.readthedocs.io/en/latest/apply.html).
- USB IDs source verification: upstream [usbutils](https://github.com/gregkh/usbutils); confirmar SPDX/license notice del fichero `usb.ids` de versión exacta al incorporarlo.
