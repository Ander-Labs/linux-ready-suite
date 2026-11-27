# Matriz de validación por plataforma

Legend: C = compile, R = runtime launch, D = functional detection, H = real hardware. C/R/D/H are independent evidence levels; policy and thresholds are in `platform-support-policy.md`.

| Target matrix | C | R | D | H / coverage |
|---|---:|---:|---:|---|
| Debian 12 WSL2 x86_64 (current) | PASS for Rust `cargo check` + frontend check/build | BLOCKED by sandbox loopback `EPERM`; GUI confirmation requested in user WSL | not validated; only WSL/virtual context observable | not equivalent to Linux bare metal; no physical claims |
| Ubuntu LTS x86_64 bare metal + Live | pending | pending | pending | laptop + desktop, Intel/AMD CPU, iGPU + vendor dGPU, Wi-Fi chipset variants |
| Fedora current/supported x86_64 bare metal + Live | pending | pending | pending | kernel/firmware variation and Secure Boot |
| Linux Mint supported release x86_64 | pending | pending | pending | Ubuntu base but version-specific rules |
| Debian stable x86_64 | pending | pending | pending | kernel/firmware older support track |
| openSUSE Leap/Tumbleweed | pending | pending | pending | distro/kernel cadence distinct |
| Windows 11 x86_64 | pending | pending | pending | UEFI, WMI providers, DXGI, storage controllers, battery laptop |
| Windows 10 x86_64 legacy (conditional) | pending | pending | pending | only if ESU/LTSC and security support policy approved |
| Windows ARM64 P2 | pending | pending | pending | architecture/build/API availability |
| macOS Intel supported deployment target | pending | pending | pending | Intel models and support constraints |
| macOS Apple Silicon arm64 | pending | pending | pending | native OS and Linux Live virtualization/boot limitations distinct |
| Linux ARM64 SBC/laptop P1 | pending | pending | pending | SMBIOS may be absent, sensors and PCI vary |

Required device classes by per-platform run: CPU/topology/RAM, GPU, PCI/USB, Wi-Fi/Bluetooth, audio, display, storage+health where permission, battery, camera test, suspend/resume manual, touchpad, Secure Boot/firmware; each log supported/unsupported/permission denied and method. Use representative hardware model list chosen by market, not “all devices”. Run each with normal user; separate consented admin path only if approved. Add negative VM/no-sensor fixture. CI success never satisfies H.
