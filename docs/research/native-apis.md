# Investigación de APIs nativas

La matriz comparada está en `../architecture/platform-capabilities.md`. Esta página documenta estrategia y fuentes; no certifica cobertura de hardware.

## Windows

- Inventario: WMI/CIM y clases `Win32_*` para CPU, board, memoria, discos, red; SetupAPI/Configuration Manager para device interfaces, propiedades y drivers. WMI está orientado a administración y varía por provider; consultas acotadas, read-only, timeout y no invocar métodos.
- GPU: DXGI enumera adaptadores/output y datos generales; Performance Counters administran métricas pero Microsoft señala no son adecuados para muestreo >1 Hz; usar APIs de proceso/memoria directas o APIs GPU vendor documentadas según necesidad. Temperatura/potencia no prometidas por DXGI.
- Storage: Storage Management APIs/CIM y NVMe/SMART pass-through de acuerdo a controlador/permiso; RAID/USB puede no transmitir health. No ejecutar test ni firmware IOCTL.
- Power: `GetSystemPowerStatus`, Battery class interfaces para campos individuales. No controlar power profile.
- SMBIOS/firmware: WMI SMBIOS/firmware interfaces; Secure Boot API específica. Registro solo lectura y con razón concreta; preferir API soportada.
- Logs: Event Log/ETW con filtro de eventos relevantes y rango temporal. No exportar logs completos.

## Linux

- `/proc` y `/sys` son interfaces kernel para estadísticas/configuración/dispositivos; separar ABI documentada de rutas inestables. `udev` agrega device graph y eventos; no requiere subprocess `udevadm` si librería nativa disponible.
- PCI/USB desde sysfs/udev; firmware/SMBIOS DMI sysfs. UEFI variables pueden estar permissioned; nunca escribir `efivarfs`.
- Sensores `hwmon`, `thermal`, `power_supply`: driver y kernel-dependent. Consultar solo `*_input` y metadata ABI; no `*_enable`, thresholds ni controls.
- GPU DRM sysfs/Mesa; la información básica puede existir sin telemetría del vendor. NetworkManager D-Bus sólo si presente, no como dependencia; usar netlink para interfaces sin leer secretos.
- SMART/NVMe requiere interfaces y a veces root/capabilities. No asumir `smartctl` instalado; subprocess externo solo como adapter opcional revisado y args estáticos, o ioctl read-only explícito.
- Logs journal/kmsg son opcionales y permissioned; PSI (`/proc/pressure`) disponible según kernel/configuración.

## macOS

- IOKit/IORegistry expone árbol dinámico de dispositivos; la fuente del registry consultada es documentación archivada, validar símbolos/macOS deployment target actual antes de desarrollar.
- SystemConfiguration/Network APIs para interfaces/estado; evitar acceder a contraseñas o datos Wi-Fi sensibles.
- Metal `MTLDevice` identifica GPU disponible y propiedades; esto no implica lecturas de temperatura/potencia.
- Energía `IOPowerSources` para batería/estado; current Apple docs list `IOPSCopyPowerSourcesInfo`, `IOPSCopyPowerSourcesList` and `IOPSGetPowerSourceDescription`; confirm availability and permission by target version. Disk Arbitration/IOKit para discos; SMART varía por interfaz/driver.
- CoreAudio/AVFoundation solo para test funcional con acción del usuario, no para abrir sensores silenciosamente.
- Intel y Apple Silicon difieren: drivers, boot policy, APIs y posibilidad de Linux nativo; reglas por arquitectura/hardware separadas.

## Fuentes oficiales consultadas

Windows: [CIM hardware classes](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/computer-system-hardware-classes), [SetupAPI interface usage](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/using-a-device-interface), [DXGI](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/d3d10-graphics-programming-guide-dxgi), [Battery information](https://learn.microsoft.com/en-us/windows/win32/power/battery-information), [Performance Counters](https://learn.microsoft.com/en-us/windows/win32/perfctrs/about-performance-counters), [secure device access](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/creating-secure-device-installations).

Linux: [hwmon interface](https://docs.kernel.org/hwmon/sysfs-interface.html), [thermal sysfs](https://docs.kernel.org/driver-api/thermal/sysfs-api.html), [sysfs](https://docs.kernel.org/filesystems/sysfs.html), [udev docs](https://www.freedesktop.org/software/systemd/man/latest/udev.html), [NVMe admin commands](https://nvmexpress.org/specifications/).

macOS: [IORegistry (archived)](https://developer.apple.com/library/archive/documentation/DeviceDrivers/Conceptual/IOKitFundamentals/TheRegistry/TheRegistry.html), [Metal GPU](https://developer.apple.com/documentation/metal/getting-the-default-gpu), current [IOPowerSources](https://developer.apple.com/documentation/iokit/iopowersources_h), [SystemConfiguration](https://developer.apple.com/documentation/systemconfiguration).

## Limitación de investigación

Los endpoints exactos, mínimos de SO, permisos por clase, campos por hardware y disponibilidad de cada sensor requieren compilar y ejecutar por plataforma. Eso está fuera del entorno WSL y queda para fases de validación.
