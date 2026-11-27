# Matriz de capacidades por plataforma

**Estado general: SUPPORTED por documentación; cobertura de dispositivo real UNKNOWN hasta pruebas.** Las APIs no prometen que cada fabricante exponga el dato. “Usuario normal” es una hipótesis a validar por versión/driver y no autorización universal.

| Dato/capacidad | Windows | Linux nativo | macOS | Permiso/riesgo / fallback |
|---|---|---|---|---|
| SO, CPU, RAM, procesos y métricas base | Win32 (GetSystemTimes, GlobalMemoryStatusEx), CIM/WMI | `/proc`, `sysconf`, `/proc/stat`, sysinfo; cgroups/VM afectan valores | APIs system/libproc/host stats; System Information | low privilege; detectar contenedor/VM y separar visible vs físico |
| CPU CPUID/topología/ISA | CPUID / APIs topology, CIM | CPUID en x86 + sysfs topology | sysctl/hardware API puede ocultar detalles; ISA condicionada | privilegios no típicos; CPUID solo para ISA y arquitectura soportada |
| PCI/USB y controladores | SetupAPI + Configuration Manager; WMI complementa | sysfs `/sys/bus/pci`, `/sys/bus/usb`, udev | IOKit/IORegistry, SystemConfiguration según dispositivo | propiedades accesibles varían; seriales sensibles; enumeración read-only |
| GPU/adaptadores | DXGI enumera adaptadores/salidas; contadores vendor específicos | DRM/sysfs, Mesa/vendor APIs, `lspci` no embebido | Metal `MTLDevice`/registry ID | modelo ≠ telemetría de temp/power; no abrir raw device sin permiso |
| temperaturas, fan, voltaje/potencia | WMI/controladores/vendor APIs; poca garantía genérica | hwmon `/sys/class/hwmon`, thermal sysfs, drivers | datos públicos limitados/IOKit específicos | sensores optativos y semántica vendor; polling acotado, no escribir sysfs |
| discos y salud | Storage APIs, CIM, pass-through sujeto a permisos/driver | `/sys`, ioctl; NVMe/SMART mediante API o helper externo validado | Disk Arbitration/IOKit; smartmontools externo | SMART puede no atravesar RAID/USB; puede requerir elevación, nunca asumir salud si ausente |
| batería/energía | `GetSystemPowerStatus`, Battery class IOCTL | `/sys/class/power_supply`, UPower opcional | IOPowerSources/IOKit, revisar API vigente | campos opcionales, agregado vs batería individual; sin cambiar perfil energía |
| red/radio | IP Helper/Network APIs, WMI, SetupAPI | netlink/sysfs; NetworkManager D-Bus opcional | SystemConfiguration/Network framework | no consultar credenciales/llaves; SSID/MAC se redactan por defecto |
| audio/display/cámara | SetupAPI, DXGI, Media Foundation (selección/consulta requiere APIs por clase) | DRM/KMS, ALSA/PipeWire portals/udev; capacidades por permisos de sesión | IOKit, CoreAudio/AVFoundation según intención | acceso a stream de mic/cámara solo test guiado con permiso; inventario no activa stream |
| firmware/SMBIOS/UEFI/Secure Boot | SMBIOS/WMI, APIs de firmware, Secure Boot APIs | DMI sysfs, efivarfs/read-only query, `bootctl` no asumir instalado | Apple platform specifics; T2/Apple Silicon restringe | datos a veces root; evitar efivar write; no inferir instalación Linux desde firmware |
| logs, presión y throttling | ETW/event log/perf counters (filtrado) | journal opcional, kernel logs permissioned; PSI `/proc/pressure` | unified logging limitado y permisos | solo fuentes relevantes, redacción, cuota; no recolectar logs completos |
| software instalado | Registry/Windows Installer APIs y apps packages; WMI incompleto | paquetes según distro; Flatpak/Snap/AppImage; no fuente única | pkg receipts/LaunchServices; no inventario universal | respetar usuario; no escanear home ni enumerar documentos |

## API y política

- Windows: usar WMI/CIM para clases documentadas de inventario; SetupAPI/Configuration Manager para device interfaces/propiedades; DXGI para adaptadores; Storage/Power API para el contrato específico. `Performance Counters` diseñados para diagnósticos administrativos y Microsoft advierte no recolectar más de una vez/s para alta frecuencia. No leer Registry salvo fuente sin API mejor y justificación registrada. Cualquier `IOCTL` valida device/interface/output length; no invocar métodos WMI ni instalar drivers.
- Linux: leer ABI oficial `/proc`, `/sys`, netlink, udev, D-Bus solo si el servicio está disponible. hwmon/thermal son driver-dependent; el ABI tiene atributos de lectura/escritura: nunca escribir en la función de monitorización. DMI, efivarfs, SMART, USB raw pueden denegar acceso; informar permiso insuficiente.
- macOS: IOKit/IORegistry para propiedades de dispositivos visibles, SystemConfiguration para interfaces/red, Metal para GPU; verificar APIs soportadas y permisos/TCC por caso. No usar API privada ni asumir que Apple Silicon expone sensores o boot/kernel fields equivalentes.

## Evidencia oficial de base

- Windows: [WMI/CIM hardware classes](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/computer-system-hardware-classes), [device interfaces](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/using-a-device-interface), [DXGI](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/d3d10-graphics-programming-guide-dxgi), [power](https://learn.microsoft.com/en-us/windows/win32/power/battery-information), [Performance Counters](https://learn.microsoft.com/en-us/windows/win32/perfctrs/about-performance-counters).
- Linux: [hwmon ABI](https://docs.kernel.org/hwmon/sysfs-interface.html), [thermal sysfs](https://docs.kernel.org/driver-api/thermal/sysfs-api.html), [sysfs](https://docs.kernel.org/filesystems/sysfs.html), [udev](https://www.freedesktop.org/software/systemd/man/latest/udev.html).
- macOS: [IORegistry](https://developer.apple.com/library/archive/documentation/DeviceDrivers/Conceptual/IOKitFundamentals/TheRegistry/TheRegistry.html), [Metal GPU](https://developer.apple.com/documentation/metal/getting-the-default-gpu), current [IOPowerSources C API](https://developer.apple.com/documentation/iokit/iopowersources_h), [SystemConfiguration](https://developer.apple.com/documentation/systemconfiguration).

Para versión mínima, diferencias detalladas y riesgos se necesita validar SDK target por plataforma en Fase 1; esta matriz no sustituye pruebas en máquinas.
