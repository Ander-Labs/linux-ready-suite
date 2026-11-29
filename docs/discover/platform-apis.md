# Discover: API y dependencia para OS

## Decisión F2.2

El primer recopilador usa Rust `std` (`env::consts` para familia/OS/arquitectura) y lectura de archivos de sistema en Linux (`/etc/os-release`, `/proc/sys/kernel/osrelease`, `/sys/class/dmi/id/sys_vendor`). No incorpora crate externo: `sysinfo` más reciente disponible en docs.rs es 0.40.4 y requiere Rust 1.95, por encima del MSRV 1.90. La lectura es local, de solo lectura, sin permisos de administrador y sin unsafe. El crate Discover mantiene `forbid(unsafe_code)`.

Linux: `os-release` (freedesktop, especificación administrada por freedesktop/systemd) ofrece ID, PRETTY_NAME y VERSION_ID; procfs/sysfs dependen de kernel y pueden faltar en contenedores/WSL. WSL se reconoce por marcadores Microsoft/WSL del kernel Linux y se presenta como el guest Linux, nunca como Windows host. Virtualización no confirmada permanece desconocida con advertencia. No se ejecutan comandos para detectar el entorno.

Windows: `std::env::consts` sólo aporta target OS/arquitectura, insuficiente para versión/build y distribución. Candidatos para siguiente adaptación: Win32 `RtlGetVersion`/Version Helper y `GetNativeSystemInfo` vía `windows` crate (MIT/Apache-2.0; Rust 1.90 y firmas/permisos deben verificarse contra versión fijada antes de añadir). `sysinfo` actual no cumple MSRV. Implementación no disponible ni validada en F2.2.

macOS: `std::env::consts` sólo aporta target compile-time. `sysctlbyname` es API nativa para kernel/product version; requiere binding (libc usa unsafe y no es admisible en el crate core sin excepción aislada/aprobada). La futura opción preferida es `objc2`/Foundation o un adaptador FFI encapsulado revisado; no añadir dependencias antes de verificar versión/MSRV/licencia/dependencias. Implementación no disponible ni validada en F2.2.

## Candidatos revisados

| Opción | Evaluación para OS F2.2 | Decisión |
|---|---|---|
| `std::env::consts` | sin dependencia, estable, safe; informa target de compilación, no versión instalada | Usar sólo OS/familia/arquitectura |
| procfs, sysfs, os-release | interfaces Linux locales, cero crates, parcialmente ausentes/virtualizadas | Usar para Linux, availability por campo |
| `sysinfo` 0.40.4 | multiplataforma, licencia dual MIT/Apache-2.0; MSRV 1.95 | Rechazar: excede MSRV 1.90 y no cubre todos los campos |
| `libc` | bindings amplios pero FFI unsafe en llamadas OS; licencia MIT/Apache-2.0 | No añadir al core safe |
| `windows` | bindings nativos tipados; versión/MSRV exactos a revisar al implementar | Candidato Windows, no instalado |
| `wmi` | depende de WMI/CIM en Windows; útil para datos, overhead de COM y específico Windows | No necesario para OS base |
| `nix` | wrappers POSIX con alcance Linux/macOS; no resuelve versión distro | No necesario |
| `tauri-plugin-os` | depende de Tauri y del adaptador Desktop | Excluido del motor core |

Fuentes consultadas: [Rust std env::consts](https://doc.rust-lang.org/std/env/consts/index.html), [sysinfo docs/crate](https://docs.rs/crate/sysinfo/latest), [freedesktop os-release](https://www.freedesktop.org/software/systemd/man/latest/os-release.html), [Linux procfs documentation](https://docs.kernel.org/filesystems/proc.html), [Windows Version Helper](https://learn.microsoft.com/en-us/windows/win32/sysinfo/version-helper-apis).

## Estado de cobertura

| Plataforma | Evidencia de código | Estado |
|---|---|---|
| Linux | `std`, `/etc/os-release`, procfs, sysfs; compilado y prueba host requerida | Implementado; host real pendiente de captura inspeccionable |
| Windows | stub declara nombre de target y advertencia de adaptador ausente | No verificado |
| macOS | stub declara nombre de target y advertencia de adaptador ausente | No verificado |

Las señales DMI y cgroup identifican indicios, no constituyen prueba universal de virtualización. Valores no disponibles permanecen ausentes con `Availability::Unavailable`.
