# Registro de fuentes oficiales

**Consultadas:** 2026-11-26. Actualidad del contenido puede variar. Este inventario no concede derecho a redistribuir catálogos ajenos: confirmar términos/licencia por cada dato y antes de empaquetar.

| Editor | Fuente y uso previsto | Evidencia / limitación |
|---|---|---|
| Tauri | [SvelteKit](https://v2.tauri.app/start/frontend/sveltekit/), [capabilities](https://v2.tauri.app/reference/config/), [prerequisites](https://v2.tauri.app/start/prerequisites/) | integra frontend estático; permisos por capability; guías de dependencias nativas |
| Rust | [release/edition](https://doc.rust-lang.org/releases.html), [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html) | Rust 2024 estable; en corte figura Rust 1.100.0 (12 nov); resolver/manifest revisar al implementar |
| Canonical | [Ubuntu Certified](https://ubuntu.com/certified) | certificación oficial por hardware/Ubuntu scope; licencia/redistribución y API de consulta por validar |
| Debian | [Debian hardware](https://www.debian.org/releases/stable/amd64/ch02s01.en.html), [wiki hardware](https://wiki.debian.org/Hardware) | docs para requisitos/soporte; wiki evidencia comunitaria, no certificación |
| Fedora | [hardware overview](https://docs.fedoraproject.org/) | documentación de instalación/compatibilidad; modelo catalog data aún por descubrir |
| Linux Mint | [installation guide](https://linuxmint-installation-guide.readthedocs.io/en/latest/) | requisitos generales, no garantía de hardware SKU |
| openSUSE | [hardware requirements](https://doc.opensuse.org/documentation/leap/startup/html/book-startup/cha-installation.html) | requisitos de producto, no matriz completa de IDs |
| Kernel Linux | [hwmon](https://docs.kernel.org/hwmon/sysfs-interface.html), [thermal](https://docs.kernel.org/driver-api/thermal/sysfs-api.html), [sysfs](https://docs.kernel.org/filesystems/sysfs.html) | interfaz ABI general, soporte depende de drivers |
| systemd/udev | [udev](https://www.freedesktop.org/software/systemd/man/latest/udev.html) | evento y propiedades de dispositivos; distro/service dependiente |
| fwupd/LVFS | [fwupd docs](https://fwupd.github.io/libfwupdplugin/), [LVFS](https://fwupd.org/) | evidencia de firmware/cab firmware y dispositivo; no instalar/actualizar en V1 |
| Microsoft | [WSL FAQ](https://learn.microsoft.com/en-us/windows/wsl/faq), [CIM hardware](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/computer-system-hardware-classes), [DXGI](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/d3d10-graphics-programming-guide-dxgi) | fuente primaria de WSL/API Windows; respetar scope/version |
| Apple | [IOKit registry](https://developer.apple.com/library/archive/documentation/DeviceDrivers/Conceptual/IOKitFundamentals/TheRegistry/TheRegistry.html), [Metal](https://developer.apple.com/documentation/metal), [IOPowerSources](https://developer.apple.com/documentation/iokit/iopowersources_h), [SystemConfiguration](https://developer.apple.com/documentation/systemconfiguration) | IORegistry architecture URL archived; current energy/network API references exist; confirm availability/API deprecation per deployment target |
| Intel/AMD/NVIDIA | [Intel Linux docs](https://www.intel.com/content/www/us/en/developer/topic-technology/open/overview.html), [AMD ROCm docs](https://rocm.docs.amd.com/), [NVIDIA Linux drivers](https://docs.nvidia.com/) | fuentes vendor; licencias/support scope específicas y no portables |
| Mesa | [Mesa docs](https://docs.mesa3d.org/) | documentación del driver stack; no certifica cada equipo |
| Rust crates | [docs.rs](https://docs.rs/), repositorios enlazados en `rust-libraries.md` | docs/versiones son fuente del crate; validar tag/package, manifest y advisories al pin |

## Fecha, actualización, licencia y redistribución

- La fecha de consulta de los enlaces de este registro es 2026-11-26; product docs y APIs mutan sin avisar. Al construir catálogo, guardar fecha consultada, versión/release tag o snapshot, y revisar por calendario/alerta de upstream. No se constató en esta pasada una API de feed/licencia reutilizable para todas las fuentes.
- Canonical Certified Hardware tiene fichas oficiales; para redistribuir registros/branding o consultar en lote hay que revisar términos/robots/API de Canonical; hasta entonces solo citar/linkear registro y licencia de dataset es **UNKNOWN**.
- Distro documentation (Debian/Fedora/Mint/openSUSE) permite consultar páginas por release; derechos de compilación de un catálogo derivado deben revisarse en el sitio/asset específico; no copiar tablas masivamente ni asumir que el código del proyecto licencia la base de datos.
- Linux kernel docs y documentación de APIs de Microsoft/Apple describen interfaces y pueden contener ejemplos; texto, marcas, logos y dumps de hardware tienen obligaciones separadas. LinuxReady solo enlazará y registrará referencias inicialmente.
- fwupd/LVFS metadata y firmware packages tienen términos propios; no descargar ni redistribuir firmware durante evaluación de compatibilidad. Presencia en LVFS prueba publicación/availability dentro del ámbito, no que LinuxReady pueda empaquetarlo.
- Crate docs/repo fijan software licenses pero no cubren automaticamente assets, native libs, registry data ni runtime system libraries. Para release, resolver LICENSE/NOTICE y obligaciones transitivas desde el artefacto realmente construido.
- Método propuesto de mantenimiento de fuente: alta manual aprobada → guardar metadata/digest/scope → monitoreo de release/pages → revisión de cambios → marcar expiración/invalidation. Scraping indiscriminado está descartado.

Para cada fuente de reglas en producción se debe grabar URL exacta, fecha de publicación/acceso, versión y alcance, método de ingestión, licencia, redistribución, revisión/expiry y evidencia raw minimizada. Preferir API pública/export oficial, ingesta manual revisada y links de origen. No scraping masivo de webs de fabricantes.
