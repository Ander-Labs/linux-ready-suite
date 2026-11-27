# WSL y WSLg: límites del entorno de desarrollo

**Estado de este entorno: VERIFIED WSL2; cobertura de hardware físico UNKNOWN.** Microsoft describe WSL2 como VM utilitaria con kernel Linux, con diferencias intencionales respecto a Linux instalado en hardware.

## Hechos y límites

- `/proc/version` y release indican `microsoft-standard-WSL2`; esto permite detectar contexto WSL. Debe tratarse como virtualizado/híbrido, no Linux bare metal.
- WSL2 GPU paravirtualiza mediante `/dev/dxg` hacia GPU Windows. Un nodo o renderer GPU no prueba que Linux posea/controla la tarjeta ni expone sensores idénticos al driver nativo.
- USB/serial no está disponible por defecto en WSL2. USBIPD-WIN puede conectar dispositivos tras una acción explícita del host; esa conexión no se debe iniciar desde LinuxReady automáticamente.
- WSLg da soporte a aplicaciones GUI Linux y puede ofrecer aceleración gráfica; no representa un boot Live de una distro instalada. Configuración puede deshabilitar GUI o GPU.
- No documentado como cobertura uniforme desde WSL: SMART, temperaturas, batería, firmware SMBIOS/UEFI, EC, controladores físicos, sensores y suspensión. Todos deben quedar `UNKNOWN`/`UNAVAILABLE` hasta evidencia directa.
- WSL mezcla FS Linux y Windows interop; no llamar binarios Windows ni leer rutas del host para conseguir inventario sin autorización específica. LinuxReady no debe inspeccionar anfitrión Windows.

## Detección propuesta

Usar varios indicios: DMI product/vendor `Microsoft Corporation` si accesible, kernel release con `microsoft`/`WSL`, variables/mounts WSL, `/dev/dxg`, WSLg env. La clasificación tiene confidence y razón; falsos positivos/negativos posibles. Presentar: **“Linux dentro de WSL; algunas lecturas describen recursos virtualizados y no verifican Linux instalado directamente”**. No inferir host OS, modelo exacto de hardware ni licencia.

## Validación

Separar targets CI/QA: Debian WSL2 headless; WSLg; distro Linux VM; Live USB físico; distro bare metal. Ver matriz en `../testing/hardware-validation-matrix.md`. Toda función WSL debe tener fixture/expected availability y nunca hacer acceso privilegiado al host.

Fuentes: [Microsoft WSL FAQ](https://learn.microsoft.com/en-us/windows/wsl/faq), [WSL config](https://learn.microsoft.com/en-us/windows/wsl/wsl-config), [WSLg GUI apps](https://learn.microsoft.com/en-us/windows/wsl/tutorials/gui-apps), [GPU in WSL](https://learn.microsoft.com/en-us/windows/ai/directml/gpu-cuda-in-wsl).
